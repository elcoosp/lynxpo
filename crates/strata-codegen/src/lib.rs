//! `strata-codegen` v1 — the M2 compiler.
//!
//! Parses one restricted-TypeScript spec (`spec/<module>.spec.ts`) with
//! [`oxc_parser`], validates it against the Strata restricted subset with
//! spanned diagnostics (zero panics), and emits:
//! - a typed [`ModuleSpec`] IR (JSON),
//! - a Nitro classic spec (`<Module>.nitro.ts`) + `nitro.json`,
//! - Lynx autolink inputs (`types/index.d.ts` + `lynx.lib.json`),
//! - Rust/Swift/Kotlin/Java glue,
//! - dual facades + package exports,
//! - contract tests, playground demo metadata, and a mods-registry row,
//! - Class-C view skeletons + dual registration metadata.
//!
//! `strata-codegen generate --all --check` gates golden artifacts and emitter
//! idempotency; `strata-codegen doctor` checks pins/spec health.

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, PropertyKey, Statement, TSInterfaceDeclaration, TSSignature};
use oxc_parser::Parser;
use oxc_span::{SourceType, Span};
use serde::{Deserialize, Serialize};

mod artifacts;
mod glue_secure_store;
mod view;

/// The platform set a module supports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Ios,
    Android,
}

/// The thread invariant declared by a method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Thread {
    Js,
    Main,
}

/// The module class from RFC-STRATA-002 §3.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Class {
    A,
    B,
    C,
}

/// A spanned diagnostic. `span` is a byte range into the spec source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub span: (u32, u32),
}

impl Diagnostic {
    fn at(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span: (span.start, span.end),
        }
    }

    /// Render as `line:col: message` (1-based) against `source`.
    #[must_use]
    pub fn render(&self, source: &str) -> String {
        let (line, col) = line_col(source, self.span.0);
        format!("{line}:{col}: {}", self.message)
    }
}

fn line_col(source: &str, offset: u32) -> (usize, usize) {
    let upto = &source[..offset as usize];
    let line = upto.matches('\n').count() + 1;
    let col = upto.rfind('\n').map_or(upto.len(), |n| upto.len() - n - 1) + 1;
    (line, col)
}

/// One method of the spec.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodSpec {
    pub name: String,
    /// Raw parameter declarations, e.g. `style: 'light' | 'medium'`.
    pub params: Vec<String>,
    pub return_type: String,
    pub signature: String,
    pub thread: Thread,
    pub is_async: bool,
    pub hot: bool,
    pub permissions: Vec<String>,
}

/// One Class-C view property.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewProp {
    pub name: String,
    pub ty: String,
    pub optional: bool,
}

/// The Class-C view declared by a spec (`@view <ElementName>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewSpec {
    pub element: String,
    pub props: Vec<ViewProp>,
}

/// The validated spec IR for one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSpec {
    pub module: String,
    pub interface_name: String,
    pub platforms: Vec<Platform>,
    pub class: Class,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_package: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<ViewSpec>,
    pub methods: Vec<MethodSpec>,
}

/// Parse and validate a spec. Returns all diagnostics, never panics.
///
/// # Errors
/// Returns a non-empty [`Diagnostic`] list when the source is syntactically
/// invalid or violates the restricted subset.
pub fn compile(source: &str) -> Result<ModuleSpec, Vec<Diagnostic>> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();

    if !parsed.diagnostics.is_empty() {
        let diagnostics = parsed
            .diagnostics
            .iter()
            .map(|d| Diagnostic {
                message: format!("syntax error: {}", d.message),
                span: d.labels.first().map_or((0, source.len() as u32), |label| {
                    let span = label.span();
                    (span.start, span.end)
                }),
            })
            .collect();
        return Err(diagnostics);
    }

    let comments = &parsed.program.comments;
    let mut diagnostics = Vec::new();
    let mut found: Option<(&TSInterfaceDeclaration<'_>, u32)> = None;

    for statement in &parsed.program.body {
        match statement {
            Statement::ExportDeclaration(export) => {
                if let Declaration::TSInterfaceDeclaration(iface) = &export.declaration {
                    found = Some((iface, export.span.start));
                    break;
                }
            }
            Statement::TSInterfaceDeclaration(iface) => {
                found = Some((iface, iface.span.start));
                break;
            }
            _ => {}
        }
    }

    let Some((iface, doc_start)) = found else {
        return Err(vec![Diagnostic {
            message: "expected exactly one exported `interface <Name>Spec { ... }`".to_string(),
            span: (0, source.len() as u32),
        }]);
    };

    let interface_doc = doc_before(source, comments, doc_start).unwrap_or_default();
    validate_annotations(
        interface_doc,
        iface.span,
        &[
            "module",
            "platforms",
            "class",
            "native",
            "native-package",
            "view",
            "core",
            "permission",
        ],
        &mut diagnostics,
    );
    let module = annotation_value(interface_doc, "module");
    let platforms_raw = annotation_value(interface_doc, "platforms");
    let class_raw = annotation_value(interface_doc, "class");
    let native_raw = annotation_value(interface_doc, "native");
    let native_package_raw = annotation_value(interface_doc, "native-package");
    let view_raw = annotation_value(interface_doc, "view");

    let module = match module {
        Some(module) => Some(module),
        None => {
            diagnostics.push(Diagnostic::at(
                "missing `@module <name>` on the interface doc comment",
                iface.span,
            ));
            None
        }
    };
    let platforms = match platforms_raw {
        Some(raw) => parse_platforms(&raw, iface.span, &mut diagnostics),
        None => {
            diagnostics.push(Diagnostic::at(
                "missing `@platforms ios,android` on the interface doc comment",
                iface.span,
            ));
            Vec::new()
        }
    };
    let class = match class_raw.as_deref() {
        Some("A") => Some(Class::A),
        Some("B") => Some(Class::B),
        Some("C") => Some(Class::C),
        Some(other) => {
            diagnostics.push(Diagnostic::at(
                format!("invalid `@class {other}` (expected A, B or C)"),
                iface.span,
            ));
            None
        }
        None => {
            diagnostics.push(Diagnostic::at(
                "missing `@class A|B|C` on the interface doc comment",
                iface.span,
            ));
            None
        }
    };

    let native_name = match native_raw {
        Some(name) if valid_identifier(&name) => Some(name),
        Some(name) => {
            diagnostics.push(Diagnostic::at(
                format!("invalid `@native {name}`; expected a PascalCase identifier"),
                iface.span,
            ));
            None
        }
        None => None,
    };

    let native_package = match native_package_raw {
        Some(package) if valid_package(&package) => Some(package),
        Some(package) => {
            diagnostics.push(Diagnostic::at(
                format!("invalid `@native-package {package}`; expected a dotted package name"),
                iface.span,
            ));
            None
        }
        None => None,
    };

    let mut view = None;
    if let Some(element) = view_raw {
        if class != Some(Class::C) {
            diagnostics.push(Diagnostic::at(
                "`@view` is only valid with `@class C`",
                iface.span,
            ));
        }
        if !valid_identifier(&element) {
            diagnostics.push(Diagnostic::at(
                format!("invalid `@view {element}`; expected a PascalCase identifier"),
                iface.span,
            ));
        }
        let mut props = Vec::new();
        for member in &iface.body.body {
            let TSSignature::TSPropertySignature(property) = member else {
                continue;
            };
            let PropertyKey::StaticIdentifier(key) = &property.key else {
                diagnostics.push(Diagnostic::at(
                    "view property names must be static identifiers",
                    property.span,
                ));
                continue;
            };
            let Some(annotation) = &property.type_annotation else {
                diagnostics.push(Diagnostic::at(
                    format!("view property `{}` must declare a type", key.name),
                    property.span,
                ));
                continue;
            };
            let ty = text(source, annotation.span)
                .trim()
                .strip_prefix(':')
                .unwrap_or_default()
                .trim()
                .to_string();
            if !valid_view_type(&ty) {
                diagnostics.push(Diagnostic::at(
                    format!(
                        "unsupported view property type `{ty}` for `{}`; allowed: \
                         string, number, boolean, unknown, null, string-literal unions, \
                         arrays, and Record<string, V>",
                        key.name
                    ),
                    annotation.span,
                ));
                continue;
            }
            let doc = doc_before(source, comments, property.span.start).unwrap_or_default();
            validate_annotations(doc, property.span, &["prop", "default"], &mut diagnostics);
            props.push(ViewProp {
                name: key.name.as_str().to_string(),
                ty,
                optional: property.optional,
            });
        }
        view = Some(ViewSpec { element, props });
    }

    let mut methods = Vec::new();
    let mut method_names = std::collections::BTreeSet::new();
    for member in &iface.body.body {
        let TSSignature::TSMethodSignature(method) = member else {
            if view.is_some() && matches!(member, TSSignature::TSPropertySignature(_)) {
                continue;
            }
            diagnostics.push(Diagnostic::at(
                "only method signatures are allowed in a Strata spec",
                signature_span(member),
            ));
            continue;
        };

        if method.type_parameters.is_some() {
            diagnostics.push(Diagnostic::at(
                "generic methods are outside the restricted subset",
                method.span,
            ));
            continue;
        }
        if method.optional {
            diagnostics.push(Diagnostic::at(
                "optional methods are outside the restricted subset",
                method.span,
            ));
            continue;
        }
        let PropertyKey::StaticIdentifier(key) = &method.key else {
            diagnostics.push(Diagnostic::at(
                "method names must be static identifiers",
                method.span,
            ));
            continue;
        };
        let name = key.name.as_str().to_string();
        if !method_names.insert(name.clone()) {
            diagnostics.push(Diagnostic::at(
                format!("duplicate method `{name}`"),
                method.span,
            ));
            continue;
        }

        let Some(return_type) = &method.return_type else {
            diagnostics.push(Diagnostic::at(
                format!("method `{name}` must declare a return type"),
                method.span,
            ));
            continue;
        };
        let return_text = text(source, return_type.span)
            .trim()
            .strip_prefix(':')
            .unwrap_or_default()
            .trim()
            .to_string();

        if !valid_return_type(&return_text) {
            diagnostics.push(Diagnostic::at(
                format!(
                    "unsupported return type `{return_text}`; allowed: void, boolean, \
                     string, number, unknown, null, string-literal unions, arrays, \
                     Record<string, V>, and Promise<…> of those"
                ),
                return_type.span,
            ));
            continue;
        }

        let doc = doc_before(source, comments, method.span.start).unwrap_or_default();
        validate_annotations(
            doc,
            method.span,
            &["thread", "sync", "async", "hot", "permission"],
            &mut diagnostics,
        );
        let thread = match annotation_value(doc, "thread").as_deref() {
            Some("js") => Some(Thread::Js),
            Some("main") => Some(Thread::Main),
            Some(other) => {
                diagnostics.push(Diagnostic::at(
                    format!("invalid `@thread {other}` (expected js or main)"),
                    method.span,
                ));
                None
            }
            None => {
                diagnostics.push(Diagnostic::at(
                    format!("method `{name}` is missing `@thread js|main`"),
                    method.span,
                ));
                None
            }
        };
        let Some(thread) = thread else {
            continue;
        };

        let promises = return_text.starts_with("Promise<");
        let annotated_async = has_annotation(doc, "async");
        let annotated_sync = has_annotation(doc, "sync");
        if annotated_async && !promises {
            diagnostics.push(Diagnostic::at(
                format!("`{name}` is `@async` but does not return Promise<T>"),
                method.span,
            ));
            continue;
        }
        if annotated_sync && promises {
            diagnostics.push(Diagnostic::at(
                format!("`{name}` is `@sync` but returns Promise<T>"),
                method.span,
            ));
            continue;
        }

        let mut param_ok = true;
        let mut params = Vec::new();
        for parameter in &method.params.items {
            let raw = text(source, parameter.span).trim().to_string();
            match raw.split_once(':') {
                Some((_, ty)) if valid_atom_union(ty.trim()) => params.push(raw),
                Some((_, ty)) => {
                    diagnostics.push(Diagnostic::at(
                        format!(
                            "unsupported parameter type `{}` in `{name}`; allowed: boolean, \
                             string, number, unknown, null, string-literal unions, arrays, \
                             Record<string, V>, and unions with null",
                            ty.trim()
                        ),
                        parameter.span,
                    ));
                    param_ok = false;
                }
                None => {
                    diagnostics.push(Diagnostic::at(
                        format!("parameter in `{name}` must be written `name: type`"),
                        parameter.span,
                    ));
                    param_ok = false;
                }
            }
        }
        if !param_ok {
            continue;
        }

        let permissions = annotation_values(doc, "permission");
        let mut permission_ok = true;
        for permission in &permissions {
            if !valid_permission(permission) {
                diagnostics.push(Diagnostic::at(
                    format!(
                        "invalid `@permission {permission}`; expected \
                         `android:<permission.id>` or `ios:<Info.plist key>`"
                    ),
                    method.span,
                ));
                permission_ok = false;
            }
        }
        if !permission_ok {
            continue;
        }

        methods.push(MethodSpec {
            name,
            params,
            return_type: return_text,
            signature: text(source, method.span).trim().to_string(),
            thread,
            is_async: promises,
            hot: has_annotation(doc, "hot"),
            permissions,
        });
    }

    let has_view_props = view.as_ref().is_some_and(|view| !view.props.is_empty());
    if methods.is_empty() && !has_view_props {
        diagnostics.push(Diagnostic::at(
            "spec must declare at least one method or view property",
            iface.span,
        ));
    }

    match (module, class) {
        (Some(module), Some(class)) if diagnostics.is_empty() => Ok(ModuleSpec {
            module,
            interface_name: iface.id.name.as_str().to_string(),
            platforms,
            class,
            native_name,
            native_package,
            view,
            methods,
        }),
        _ => Err(diagnostics),
    }
}

fn signature_span(member: &TSSignature<'_>) -> Span {
    match member {
        TSSignature::TSIndexSignature(s) => s.span,
        TSSignature::TSPropertySignature(s) => s.span,
        TSSignature::TSCallSignatureDeclaration(s) => s.span,
        TSSignature::TSConstructSignatureDeclaration(s) => s.span,
        TSSignature::TSMethodSignature(s) => s.span,
    }
}

fn text(source: &str, span: Span) -> &str {
    &source[span.start as usize..span.end as usize]
}

fn parse_platforms(raw: &str, span: Span, diagnostics: &mut Vec<Diagnostic>) -> Vec<Platform> {
    let mut out = Vec::new();
    for part in raw.split(',') {
        match part.trim() {
            "ios" if !out.contains(&Platform::Ios) => out.push(Platform::Ios),
            "android" if !out.contains(&Platform::Android) => out.push(Platform::Android),
            "ios" | "android" => {}
            other => diagnostics.push(Diagnostic::at(
                format!("unsupported platform `{other}` (expected ios or android)"),
                span,
            )),
        }
    }
    if out.is_empty() {
        diagnostics.push(Diagnostic::at("`@platforms` lists no valid platform", span));
    }
    out
}

/// Find the `/** ... */` doc comment immediately preceding `node_start`.
fn doc_before<'s>(
    source: &'s str,
    comments: &[oxc_ast::ast::Comment],
    node_start: u32,
) -> Option<&'s str> {
    let mut best: Option<&oxc_ast::ast::Comment> = None;
    for comment in comments {
        if comment.span.end <= node_start
            && source[comment.span.end as usize..node_start as usize]
                .trim()
                .is_empty()
            && source[..comment.span.end as usize].ends_with("*/")
            && best.is_none_or(|b| comment.span.end > b.span.end)
        {
            best = Some(comment);
        }
    }
    let comment = best?;
    let raw = text(source, comment.span);
    let inner = raw.strip_prefix("/**")?.strip_suffix("*/")?;
    Some(inner)
}

fn has_annotation(doc: &str, name: &str) -> bool {
    doc.split_whitespace()
        .any(|token| token == format!("@{name}").as_str())
}

fn annotation_value(doc: &str, name: &str) -> Option<String> {
    let needle = format!("@{name}");
    let mut tokens = doc.split_whitespace();
    while let Some(token) = tokens.next() {
        if token == needle {
            return tokens.next().map(ToString::to_string);
        }
    }
    None
}

fn annotation_values(doc: &str, name: &str) -> Vec<String> {
    let needle = format!("@{name}");
    let mut out = Vec::new();
    let mut tokens = doc.split_whitespace().peekable();
    while let Some(token) = tokens.next() {
        if token == needle {
            while let Some(value) = tokens.peek() {
                if value.starts_with('@') {
                    break;
                }
                let Some(value) = tokens.next() else {
                    break;
                };
                out.push(value.to_string());
            }
        }
    }
    out
}

fn validate_annotations(
    doc: &str,
    span: Span,
    allowed: &[&str],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut counts = std::collections::BTreeMap::new();
    for token in doc.split_whitespace() {
        let Some(name) = token.strip_prefix('@') else {
            continue;
        };
        let name = name.trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '_');
        if name.is_empty() {
            continue;
        }
        *counts.entry(name.to_string()).or_insert(0_usize) += 1;
        if !allowed.contains(&name) {
            diagnostics.push(Diagnostic::at(
                format!(
                    "unknown annotation `@{name}`; allowed here: {}",
                    allowed
                        .iter()
                        .map(|item| format!("@{item}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                span,
            ));
        }
    }
    for (name, count) in counts {
        if count > 1 && allowed.contains(&name.as_str()) {
            diagnostics.push(Diagnostic::at(
                format!("duplicate annotation `@{name}`"),
                span,
            ));
        }
    }
}

fn valid_permission(value: &str) -> bool {
    let Some((platform, target)) = value.split_once(':') else {
        return false;
    };
    if target.is_empty() || target.contains(char::is_whitespace) {
        return false;
    }
    match platform {
        "android" => target.contains('.') && !target.contains(':'),
        "ios" => {
            target
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphabetic())
                && !target.contains(':')
        }
        _ => false,
    }
}

fn valid_package(value: &str) -> bool {
    !value.is_empty()
        && value.split('.').all(|segment| {
            let mut chars = segment.chars();
            chars
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
                && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        })
}

fn valid_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(|first| first.is_ascii_uppercase())
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn valid_view_type(raw: &str) -> bool {
    valid_value_union(raw.trim(), false)
}

fn valid_return_type(raw: &str) -> bool {
    let text = raw.trim();
    if let Some(inner) = text
        .strip_prefix("Promise<")
        .and_then(|s| s.strip_suffix('>'))
    {
        return valid_value_union(inner, true);
    }
    valid_value_union(text, true)
}

fn valid_atom_union(raw: &str) -> bool {
    valid_value_union(raw, false)
}

/// Validate a union whose members may now be atoms, arrays, records/maps, or
/// `null`. `void` is only legal as a direct return type.
fn valid_value_union(raw: &str, allow_void: bool) -> bool {
    let text = raw.trim();
    !text.is_empty()
        && split_top_level(text, '|')
            .into_iter()
            .all(|part| valid_value_type(part.trim(), allow_void))
}

fn valid_value_type(raw: &str, allow_void: bool) -> bool {
    let text = raw.trim();
    if text.is_empty() {
        return false;
    }
    match text {
        "null" | "boolean" | "string" | "number" | "unknown" => true,
        "void" => allow_void,
        _ => {
            if is_string_literal(text) {
                return true;
            }
            if let Some(inner) = text.strip_suffix("[]") {
                return valid_value_union(inner.trim(), false);
            }
            if let Some(inner) =
                strip_generic(text, "Array").or_else(|| strip_generic(text, "ReadonlyArray"))
            {
                return valid_value_union(inner, false);
            }
            if let Some(inner) =
                strip_generic(text, "Record").or_else(|| strip_generic(text, "Map"))
            {
                let args = split_top_level(inner, ',');
                return args.len() == 2
                    && matches!(args[0].trim(), "string" | "number")
                    && valid_value_union(args[1].trim(), false);
            }
            false
        }
    }
}

fn strip_generic<'a>(raw: &'a str, name: &str) -> Option<&'a str> {
    let prefix = format!("{name}<");
    raw.strip_prefix(&prefix)?.strip_suffix('>')
}

/// Split on `separator` outside of nested angle/bracket/paren/brace groups and
/// string literals, so `Record<string, string | null>` stays intact.
fn split_top_level(raw: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut depth = 0_i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, ch) in raw.char_indices() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '<' | '[' | '(' | '{' => depth += 1,
            '>' | ']' | ')' | '}' => depth = depth.saturating_sub(1),
            _ if ch == separator && depth == 0 => {
                parts.push(&raw[start..index]);
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&raw[start..]);
    parts
}

/// PascalCase module name, e.g. `secure-store` -> `SecureStore`.
fn pascal(module: &str) -> String {
    module
        .split(['-', '_'])
        .filter(|s| !s.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn snake(module: &str) -> String {
    module.replace('-', "_")
}

/// Emitted files keyed by relative path.
#[derive(Debug, Default)]
pub struct Emitted {
    pub files: Vec<(String, String)>,
}

impl Emitted {
    pub(crate) fn push(&mut self, path: impl Into<String>, contents: impl Into<String>) {
        self.files.push((path.into(), contents.into()));
    }
}

/// Render every v0 artifact for a validated spec.
#[must_use]
pub fn emit(spec: &ModuleSpec) -> Emitted {
    let mut out = Emitted::default();
    let base = pascal(&spec.module);
    let nitro_name = format!("{base}Module");

    out.push(
        format!("nitro/{nitro_name}.nitro.ts"),
        render_nitro_spec(spec, &nitro_name),
    );
    out.push("nitro.json", render_nitro_json(spec));
    out.push("types/index.d.ts", render_lynx_types(spec, &base));
    out.push("lynx.lib.json", render_lynx_lib(spec));
    out.push("facade/lynx.ts", render_lynx_facade(spec, &base));
    out.push("facade/nitro.ts", render_nitro_facade(spec, &base));
    out.push("facade/exports.json", render_facade_exports(spec));
    emit_haptics_glue(&mut out, spec);
    glue_secure_store::emit(&mut out, spec);
    artifacts::emit(&mut out, spec);
    view::emit(&mut out, spec);
    out.push(
        "spec.ir.json",
        serde_json::to_string_pretty(spec).unwrap_or_else(|_| "{}".to_string()) + "\n",
    );
    out
}

/// CamelCase instance name, e.g. `secure-store` -> `secureStore`.
fn camel(module: &str) -> String {
    let pascal = pascal(module);
    let mut chars = pascal.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// The Lynx side has no enum support, so literal unions widen to `string`.
fn lynx_return(ty: &str) -> String {
    if let Some(inner) = ty
        .trim()
        .strip_prefix("Promise<")
        .and_then(|s| s.strip_suffix('>'))
    {
        return format!("Promise<{}>", widen_union(inner.trim()));
    }
    widen_union(ty.trim())
}

fn lynx_native_name(spec: &ModuleSpec, base: &str) -> String {
    spec.native_name
        .clone()
        .unwrap_or_else(|| format!("{base}Module"))
}

fn render_lynx_facade(spec: &ModuleSpec, base: &str) -> String {
    let module_name = lynx_native_name(spec, base);
    let instance = camel(&spec.module);
    let mut iface = String::new();
    let mut object = String::new();
    for method in &spec.methods {
        let params = method
            .params
            .iter()
            .map(|param| lynx_param(param))
            .collect::<Vec<_>>()
            .join(", ");
        let names = method
            .params
            .iter()
            .filter_map(|param| param.split_once(':').map(|(name, _)| name.trim()))
            .collect::<Vec<_>>()
            .join(", ");
        iface.push_str(&format!(
            "  {}({params}): {};\n",
            method.name,
            lynx_return(&method.return_type)
        ));
        let call = format!("native.{}({names})", method.name);
        let body = if method.is_async {
            format!("Promise.resolve({call})")
        } else {
            call
        };
        object.push_str(&format!("  {}: ({names}) => {body},\n", method.name));
    }
    format!(
        "// @generated by strata-codegen v0. Do not edit.\n\
         declare const NativeModules: {{ [name: string]: any }};\n\n\
         export interface {base} {{\n{iface}}}\n\
         const native = NativeModules.{module_name} as {base};\n\n\
         export const {instance}: {base} = {{\n{object}}};\n"
    )
}

fn render_nitro_facade(spec: &ModuleSpec, base: &str) -> String {
    let module_name = format!("{base}Module");
    let instance = camel(&spec.module);
    format!(
        "// @generated by strata-codegen v0. Do not edit.\n\
         import {{ NitroModules }} from 'react-native-nitro-modules';\n\
         import type {{ {module_name} }} from '../nitro/{module_name}.nitro';\n\n\
         export const {instance}: {module_name} =\n\
         \x20 NitroModules.createHybridObject<{module_name}>('{module_name}');\n"
    )
}

/// Build-time engine selection only: no default export condition, so a bundler
/// without `strata:lynx`/`strata:nitro` fails loudly instead of guessing.
fn render_facade_exports(spec: &ModuleSpec) -> String {
    let _ = spec;
    "{\n  \"exports\": {\n    \".\": {\n      \"strata:lynx\": \"./facade/lynx.ts\",\n      \"strata:nitro\": \"./facade/nitro.ts\"\n    }\n  }\n}\n".to_string()
}

fn render_nitro_spec(spec: &ModuleSpec, nitro_name: &str) -> String {
    let base = pascal(&spec.module);
    let mut aliases: Vec<(String, String)> = Vec::new();
    let mut body = String::new();
    for method in &spec.methods {
        let mut rendered = Vec::new();
        for param in &method.params {
            let Some((name, ty)) = param.split_once(':') else {
                continue;
            };
            let (name, ty) = (name.trim(), ty.trim());
            if is_literal_union(ty) {
                let alias = format!("{base}{}{}", pascal(&method.name), pascal(name));
                let (definition, usage) = literal_union_alias(&alias, ty);
                if !aliases.iter().any(|(existing, _)| existing == &alias) {
                    aliases.push((alias.clone(), definition));
                }
                rendered.push(format!("{name}: {usage}"));
            } else {
                rendered.push(format!("{name}: {}", nitro_type(ty)));
            }
        }
        let return_type = if is_literal_union(&method.return_type) {
            let alias = format!("{base}{}Return", pascal(&method.name));
            let (definition, usage) = literal_union_alias(&alias, &method.return_type);
            if !aliases.iter().any(|(existing, _)| existing == &alias) {
                aliases.push((alias.clone(), definition));
            }
            usage
        } else {
            nitro_type(&method.return_type)
        };
        body.push_str(&format!(
            "  {}({}): {};\n",
            method.name,
            rendered.join(", "),
            return_type
        ));
    }

    let aliases = aliases
        .iter()
        .map(|(name, ty)| format!("export type {name} = {ty};\n"))
        .collect::<String>();

    format!(
        "// @generated by strata-codegen v0. Do not edit.\n\
         import type {{ HybridObject }} from 'react-native-nitro-modules';\n\n\
         {aliases}\
         export interface {nitro_name} extends HybridObject<{{ ios: 'swift'; android: 'kotlin' }}> {{\n\
         {body}}}\n"
    )
}

fn literal_union_alias(alias: &str, ty: &str) -> (String, String) {
    let parts = split_top_level(ty, '|');
    let nullable = parts.iter().any(|part| part.trim() == "null");
    let definition = parts
        .iter()
        .map(|part| part.trim())
        .filter(|part| *part != "null")
        .collect::<Vec<_>>()
        .join(" | ");
    let usage = if nullable {
        format!("{alias} | null")
    } else {
        alias.to_string()
    };
    (definition, usage)
}

/// Nitrogen cannot represent `unknown`, `object`, or `Map` directly. Keep the
/// precise type in the spec IR/facades, but emit an opaque JSON record for the
/// Nitro route. `Record` values may be an inline variant union; that is the one
/// place Nitrogen accepts non-literal unions without an alias.
const NITRO_VALUE: &str = "string | number | boolean | null";
const NITRO_OPAQUE: &str = "Record<string, string | number | boolean | null>";

fn nitro_type(raw: &str) -> String {
    nitro_type_at(raw, NITRO_OPAQUE)
}

fn nitro_type_at(raw: &str, unknown_as: &str) -> String {
    let ty = raw.trim();
    if let Some(inner) = ty
        .strip_prefix("Promise<")
        .and_then(|value| value.strip_suffix('>'))
    {
        let mapped = nitro_type_at(inner, unknown_as);
        // Nitrogen 0.37.2 generates a broken C++ bridge for
        // Promise<Record[]<...>> (missing Result type); emit the
        // array synchronously instead (the Lynx twins resolve
        // synchronously anyway).
        if mapped.ends_with("[]") && mapped.contains("Record<") {
            return mapped;
        }
        return format!("Promise<{mapped}>");
    }
    if let Some(inner) = ty
        .strip_prefix("Map<")
        .and_then(|value| value.strip_suffix('>'))
    {
        let args = split_top_level(inner, ',');
        if args.len() == 2 {
            return format!(
                "Record<{}, {}>",
                args[0].trim(),
                nitro_type_at(args[1].trim(), NITRO_VALUE)
            );
        }
    }
    if let Some(inner) = ty
        .strip_prefix("Record<")
        .and_then(|value| value.strip_suffix('>'))
    {
        let args = split_top_level(inner, ',');
        if args.len() == 2 {
            return format!(
                "Record<{}, {}>",
                args[0].trim(),
                nitro_type_at(args[1].trim(), NITRO_VALUE)
            );
        }
    }
    if let Some(inner) = ty.strip_suffix("[]") {
        return format!("{}[]", nitro_type_at(inner.trim(), unknown_as));
    }
    if let Some(inner) = ty
        .strip_prefix("Array<")
        .and_then(|value| value.strip_suffix('>'))
    {
        return format!("{}[]", nitro_type_at(inner.trim(), unknown_as));
    }
    if ty == "unknown" || ty == "object" {
        return unknown_as.to_string();
    }
    if ty.contains('|') {
        return split_top_level(ty, '|')
            .iter()
            .map(|part| nitro_type_at(part.trim(), unknown_as))
            .collect::<Vec<_>>()
            .join(" | ");
    }
    ty.to_string()
}

fn render_nitro_json(spec: &ModuleSpec) -> String {
    let base = pascal(&spec.module);
    let namespace = snake(&spec.module);
    let hybrid = format!("{base}Module");
    let implementation = format!("Hybrid{base}Module");
    format!(
        "{{\n  \"$schema\": \"https://nitro.margelo.com/nitro.schema.json\",\n  \"cxxNamespace\": [\"strata\", \"{namespace}\"],\n  \"ios\": {{ \"iosModuleName\": \"Strata{pascal}\" }},\n  \"android\": {{ \"androidNamespace\": [\"strata\", \"{namespace}\"], \"androidCxxLibName\": \"strata_{namespace}\" }},\n  \"autolinking\": {{\n    \"{hybrid}\": {{\n      \"ios\": {{ \"language\": \"swift\", \"implementationClassName\": \"{implementation}\" }},\n      \"android\": {{ \"language\": \"kotlin\", \"implementationClassName\": \"{implementation}\" }}\n    }}\n  }},\n  \"ignorePaths\": [\"**/node_modules\"]\n}}\n",
        namespace = namespace,
        pascal = base,
        hybrid = hybrid,
        implementation = implementation,
    )
}

fn render_lynx_types(spec: &ModuleSpec, base: &str) -> String {
    let mut body = String::new();
    for method in &spec.methods {
        body.push_str("  ");
        body.push_str(&method.name);
        body.push('(');
        body.push_str(
            &method
                .params
                .iter()
                .map(|param| lynx_autolink_param(param))
                .collect::<Vec<_>>()
                .join(", "),
        );
        body.push_str("): ");
        body.push_str(&lynx_autolink_type(&method.return_type));
        body.push_str(";\n");
    }
    let class_name = lynx_native_name(spec, base);
    format!(
        "// @generated by strata-codegen v0. Do not edit.\n\
         /** @lynxmodule */\n\
         export declare class {class_name} {{\n{body}}}\n"
    )
}

/// The Lynx platform codegen has no enum/union support, so literal unions are
/// widened to `string` (Nitro keeps the precise union). `null` is preserved.
fn lynx_param(param: &str) -> String {
    match param.split_once(':') {
        Some((name, ty)) => format!("{}: {}", name.trim(), widen_union(ty.trim())),
        None => param.to_string(),
    }
}

/// The pinned Lynx platform backend splits unions naively on `|`, so a union
/// nested inside a generic (for example `Promise<T | null>`) is not expressible.
/// Widen only those opaque shapes; the Nitro spec keeps the precise type.
fn lynx_autolink_param(param: &str) -> String {
    match param.split_once(':') {
        Some((name, ty)) => format!("{}: {}", name.trim(), lynx_autolink_type(ty.trim())),
        None => param.to_string(),
    }
}

fn lynx_autolink_type(ty: &str) -> String {
    let widened = widen_union(ty.trim());
    if !has_nested_union(ty.trim()) {
        return widened;
    }
    if widened.starts_with("Promise<") {
        return "Promise<any>".to_string();
    }
    if widened.ends_with("[]") {
        return "any[]".to_string();
    }
    "any".to_string()
}

fn has_nested_union(ty: &str) -> bool {
    let mut depth = 0_i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in ty.chars() {
        if let Some(active) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == active {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => quote = Some(ch),
            '<' | '[' | '(' | '{' => depth += 1,
            '>' | ']' | ')' | '}' => depth = depth.saturating_sub(1),
            '|' if depth > 0 => return true,
            _ => {}
        }
    }
    false
}

fn widen_union(ty: &str) -> String {
    let parts: Vec<&str> = ty.split('|').map(str::trim).collect();
    if !parts.iter().any(|part| is_string_literal(part)) {
        return ty.to_string();
    }
    if parts.contains(&"null") {
        "string | null".to_string()
    } else {
        "string".to_string()
    }
}

fn is_string_literal(part: &str) -> bool {
    part.len() >= 2
        && ((part.starts_with('\'') && part.ends_with('\''))
            || (part.starts_with('"') && part.ends_with('"')))
}

fn is_literal_union(ty: &str) -> bool {
    ty.split('|').any(|part| is_string_literal(part.trim()))
}

fn render_lynx_lib(spec: &ModuleSpec) -> String {
    let package = spec
        .native_package
        .clone()
        .unwrap_or_else(|| format!("com.strata.{}", spec.module.replace('-', "")));
    let mut platforms = Vec::new();
    for platform in &spec.platforms {
        match platform {
            Platform::Android => platforms.push(format!(
                "    \"android\": {{ \"packageName\": \"{package}\", \"sourceDir\": \"android\" }}"
            )),
            Platform::Ios => platforms.push("    \"ios\": { \"sourceDir\": \"ios\" }".to_string()),
        }
    }
    format!(
        "{{\n  \"name\": \"{package}\",\n  \"platforms\": {{\n{}\n  }}\n}}\n",
        platforms.join(",\n")
    )
}

/// Emit the thin OS-API shims for the haptics spike (Lynx route).
///
/// This is a per-module template until M2 generalizes glue emission. It only
/// fires when the spec still describes the expected haptics methods, so a spec
/// edit cannot silently produce a mismatched shim.
fn emit_haptics_glue(out: &mut Emitted, spec: &ModuleSpec) {
    if spec.module != "haptics" {
        return;
    }
    let expected = ["impact", "notification", "selection", "supportsHaptics"];
    if !expected
        .iter()
        .all(|name| spec.methods.iter().any(|method| method.name == *name))
    {
        return;
    }
    out.push("glue/ios/HapticsModule.h", render_haptics_objc_header());
    out.push("glue/ios/HapticsModule.m", render_haptics_objc_impl());
    out.push(
        "glue/android/com/strata/haptics/HapticsModule.java",
        render_haptics_java(),
    );
    out.push(
        "glue/nitro/HybridHapticsModule.swift",
        render_haptics_swift(),
    );
    out.push("glue/nitro/HybridHapticsModule.kt", render_haptics_kotlin());
    out.push(
        "glue/android/cpp-adapter.cpp",
        render_haptics_android_adapter(),
    );
}

fn render_haptics_android_adapter() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     #include <jni.h>\n\
     #include <fbjni/fbjni.h>\n\
     #include \"strata_hapticsOnLoad.hpp\"\n\n\
     JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM* vm, void*) {\n\
     \x20 return facebook::jni::initialize(vm, []() {\n\
     \x20   margelo::nitro::strata::haptics::registerAllNatives();\n\
     \x20 });\n\
     }\n"
    .to_string()
}

fn render_haptics_objc_header() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     #import <Foundation/Foundation.h>\n\
     #import \"HapticsModuleSpec.h\"\n\n\
     NS_ASSUME_NONNULL_BEGIN\n\n\
     /// Thin OS-API shim implementing the generated Lynx spec protocol.\n\
     @LynxNativeModule(\"HapticsModule\")\n\
     @interface HapticsModule : NSObject <HapticsModuleSpec>\n\
     @end\n\n\
     NS_ASSUME_NONNULL_END\n"
        .to_string()
}

fn render_haptics_objc_impl() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     #import \"HapticsModule.h\"\n\
     #import <UIKit/UIKit.h>\n\n\
     @implementation HapticsModule\n\n\
     + (NSDictionary<NSString *, NSString *> *)methodLookup {\n\
     \x20 return @{\n\
     \x20   @\"impact\" : NSStringFromSelector(@selector(impact:)),\n\
     \x20   @\"notification\" : NSStringFromSelector(@selector(notification:)),\n\
     \x20   @\"selection\" : NSStringFromSelector(@selector(selection)),\n\
     \x20   @\"supportsHaptics\" : NSStringFromSelector(@selector(supportsHaptics)),\n\
     \x20 };\n\
     }\n\n\
     - (void)impact:(NSString *)style {\n\
     \x20 UIImpactFeedbackStyle mapped = UIImpactFeedbackStyleMedium;\n\
     \x20 if ([style isEqualToString:@\"light\"]) {\n\
     \x20   mapped = UIImpactFeedbackStyleLight;\n\
     \x20 } else if ([style isEqualToString:@\"medium\"]) {\n\
     \x20   mapped = UIImpactFeedbackStyleMedium;\n\
     \x20 } else if ([style isEqualToString:@\"heavy\"]) {\n\
     \x20   mapped = UIImpactFeedbackStyleHeavy;\n\
     \x20 } else if ([style isEqualToString:@\"rigid\"]) {\n\
     \x20   mapped = UIImpactFeedbackStyleRigid;\n\
     \x20 } else if ([style isEqualToString:@\"soft\"]) {\n\
     \x20   mapped = UIImpactFeedbackStyleSoft;\n\
     \x20 }\n\
     \x20 UIImpactFeedbackGenerator *generator = [[UIImpactFeedbackGenerator alloc] initWithStyle:mapped];\n\
     \x20 [generator prepare];\n\
     \x20 [generator impactOccurred];\n\
     }\n\n\
     - (void)notification:(NSString *)kind {\n\
     \x20 UINotificationFeedbackType mapped = UINotificationFeedbackTypeSuccess;\n\
     \x20 if ([kind isEqualToString:@\"warning\"]) {\n\
     \x20   mapped = UINotificationFeedbackTypeWarning;\n\
     \x20 } else if ([kind isEqualToString:@\"error\"]) {\n\
     \x20   mapped = UINotificationFeedbackTypeError;\n\
     \x20 }\n\
     \x20 UINotificationFeedbackGenerator *generator = [[UINotificationFeedbackGenerator alloc] init];\n\
     \x20 [generator prepare];\n\
     \x20 [generator notificationOccurred:mapped];\n\
     }\n\n\
     - (void)selection {\n\
     \x20 UISelectionFeedbackGenerator *generator = [[UISelectionFeedbackGenerator alloc] init];\n\
     \x20 [generator prepare];\n\
     \x20 [generator selectionChanged];\n\
     }\n\n\
     - (id)supportsHaptics {\n\
     \x20 return @YES;\n\
     }\n\n\
     @end\n"
        .to_string()
}

fn render_haptics_java() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     package com.strata.haptics;\n\n\
     import android.content.Context;\n\
     import android.os.Build;\n\
     import android.os.VibrationEffect;\n\
     import android.os.Vibrator;\n\
     import com.lynx.jsbridge.LynxNativeModule;\n\
     import com.lynx.tasm.behavior.LynxContext;\n\
     import com.strata.haptics.generated.HapticsModuleSpec;\n\n\
     @LynxNativeModule(name = \"HapticsModule\")\n\
     public class HapticsModule extends HapticsModuleSpec {\n\
     \x20 public HapticsModule(LynxContext context) {\n\
     \x20   super(context);\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public void impact(String style) {\n\
     \x20   Vibrator vibrator = vibrator();\n\
     \x20   if (vibrator == null) {\n\
     \x20     return;\n\
     \x20   }\n\
     \x20   long duration;\n\
     \x20   int amplitude;\n\
     \x20   if (\"light\".equals(style)) {\n\
     \x20     duration = 20;\n\
     \x20     amplitude = 60;\n\
     \x20   } else if (\"heavy\".equals(style)) {\n\
     \x20     duration = 50;\n\
     \x20     amplitude = 255;\n\
     \x20   } else if (\"rigid\".equals(style)) {\n\
     \x20     duration = 20;\n\
     \x20     amplitude = 255;\n\
     \x20   } else if (\"soft\".equals(style)) {\n\
     \x20     duration = 40;\n\
     \x20     amplitude = 80;\n\
     \x20   } else {\n\
     \x20     duration = 35;\n\
     \x20     amplitude = 120;\n\
     \x20   }\n\
     \x20   vibrate(vibrator, duration, amplitude);\n\
     \x20   return;\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public void notification(String kind) {\n\
     \x20   Vibrator vibrator = vibrator();\n\
     \x20   if (vibrator == null) {\n\
     \x20     return;\n\
     \x20   }\n\
     \x20   if (\"warning\".equals(kind)) {\n\
     \x20     vibrate(vibrator, new long[] {0, 30, 60, 30, 60, 30}, -1);\n\
     \x20   } else if (\"error\".equals(kind)) {\n\
     \x20     vibrate(vibrator, new long[] {0, 40, 50, 40, 50, 40}, -1);\n\
     \x20   } else {\n\
     \x20     vibrate(vibrator, new long[] {0, 30, 60, 30}, -1);\n\
     \x20   }\n\
     \x20   return;\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public void selection() {\n\
     \x20   Vibrator vibrator = vibrator();\n\
     \x20   if (vibrator == null) {\n\
     \x20     return;\n\
     \x20   }\n\
     \x20   vibrate(vibrator, 15, 40);\n\
     \x20   return;\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public Object supportsHaptics() {\n\
     \x20   return Boolean.TRUE;\n\
     \x20 }\n\n\
     \x20 private Vibrator vibrator() {\n\
     \x20   return (Vibrator) mContext.getSystemService(Context.VIBRATOR_SERVICE);\n\
     \x20 }\n\n\
     \x20 private void vibrate(Vibrator vibrator, long duration, int amplitude) {\n\
     \x20   if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {\n\
     \x20     vibrator.vibrate(VibrationEffect.createOneShot(duration, amplitude));\n\
     \x20   } else {\n\
     \x20     vibrator.vibrate(duration);\n\
     \x20   }\n\
     \x20 }\n\n\
     \x20 private void vibrate(Vibrator vibrator, long[] pattern, int repeat) {\n\
     \x20   if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {\n\
     \x20     vibrator.vibrate(VibrationEffect.createWaveform(pattern, repeat));\n\
     \x20   } else {\n\
     \x20     vibrator.vibrate(pattern, repeat);\n\
     \x20   }\n\
     \x20 }\n\
     }\n"
    .to_string()
}

fn render_haptics_swift() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     import NitroModules\n\
     import UIKit\n\n\
     final class HybridHapticsModule: HybridHapticsModuleSpec {\n\
     \x20 func impact(style: HapticsImpactStyle) throws {\n\
     \x20   let generator: UIImpactFeedbackGenerator\n\
     \x20   switch style {\n\
     \x20   case .light:\n\
     \x20     generator = UIImpactFeedbackGenerator(style: .light)\n\
     \x20   case .medium:\n\
     \x20     generator = UIImpactFeedbackGenerator(style: .medium)\n\
     \x20   case .heavy:\n\
     \x20     generator = UIImpactFeedbackGenerator(style: .heavy)\n\
     \x20   case .rigid:\n\
     \x20     generator = UIImpactFeedbackGenerator(style: .rigid)\n\
     \x20   case .soft:\n\
     \x20     generator = UIImpactFeedbackGenerator(style: .soft)\n\
     \x20   default:\n\
     \x20     generator = UIImpactFeedbackGenerator(style: .medium)\n\
     \x20   }\n\
     \x20   generator.prepare()\n\
     \x20   generator.impactOccurred()\n\
     \x20 }\n\n\
     \x20 func notification(kind: HapticsNotificationKind) throws {\n\
     \x20   let generator = UINotificationFeedbackGenerator()\n\
     \x20   generator.prepare()\n\
     \x20   switch kind {\n\
     \x20   case .success:\n\
     \x20     generator.notificationOccurred(.success)\n\
     \x20   case .warning:\n\
     \x20     generator.notificationOccurred(.warning)\n\
     \x20   case .error:\n\
     \x20     generator.notificationOccurred(.error)\n\
     \x20   default:\n\
     \x20     generator.notificationOccurred(.success)\n\
     \x20   }\n\
     \x20 }\n\n\
     \x20 func selection() throws {\n\
     \x20   let generator = UISelectionFeedbackGenerator()\n\
     \x20   generator.prepare()\n\
     \x20   generator.selectionChanged()\n\
     \x20 }\n\n\
     \x20 func supportsHaptics() throws -> Promise<Bool> {\n\
     \x20   Promise.resolved(withResult: true)\n\
     \x20 }\n\
     }\n"
    .to_string()
}

fn render_haptics_kotlin() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     package com.margelo.nitro.strata.haptics\n\n\
     import android.content.Context\n\
     import android.os.Build\n\
     import android.os.VibrationEffect\n\
     import android.os.Vibrator\n\
     import com.margelo.nitro.NitroModules\n\
     import com.margelo.nitro.core.Promise\n\
     import com.margelo.nitro.strata.haptics.HapticsImpactStyle\n\
     import com.margelo.nitro.strata.haptics.HapticsNotificationKind\n\
     import com.margelo.nitro.strata.haptics.HybridHapticsModuleSpec\n\n\
     class HybridHapticsModule : HybridHapticsModuleSpec() {\n\
     \x20 override fun impact(style: HapticsImpactStyle) {\n\
     \x20   val vibrator = vibrator() ?: return\n\
     \x20   when (style) {\n\
     \x20     HapticsImpactStyle.LIGHT -> vibrate(vibrator, 20L, 60)\n\
     \x20     HapticsImpactStyle.MEDIUM -> vibrate(vibrator, 35L, 120)\n\
     \x20     HapticsImpactStyle.HEAVY -> vibrate(vibrator, 50L, 255)\n\
     \x20     HapticsImpactStyle.RIGID -> vibrate(vibrator, 20L, 255)\n\
     \x20     HapticsImpactStyle.SOFT -> vibrate(vibrator, 40L, 80)\n\
     \x20   }\n\
     \x20 }\n\n\
     \x20 override fun notification(kind: HapticsNotificationKind) {\n\
     \x20   val vibrator = vibrator() ?: return\n\
     \x20   when (kind) {\n\
     \x20     HapticsNotificationKind.SUCCESS -> vibrate(vibrator, longArrayOf(0, 30, 60, 30), -1)\n\
     \x20     HapticsNotificationKind.WARNING -> vibrate(vibrator, longArrayOf(0, 30, 60, 30, 60, 30), -1)\n\
     \x20     HapticsNotificationKind.ERROR -> vibrate(vibrator, longArrayOf(0, 40, 50, 40, 50, 40), -1)\n\
     \x20   }\n\
     \x20 }\n\n\
     \x20 override fun selection() {\n\
     \x20   val vibrator = vibrator() ?: return\n\
     \x20   vibrate(vibrator, 15L, 40)\n\
     \x20 }\n\n\
     \x20 override fun supportsHaptics(): Promise<Boolean> = Promise.resolved(true)\n\n\
     \x20 private fun vibrator(): Vibrator? =\n\
     \x20   NitroModules.applicationContext?.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator\n\n\
     \x20 private fun vibrate(vibrator: Vibrator, duration: Long, amplitude: Int) {\n\
     \x20   if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {\n\
     \x20     vibrator.vibrate(VibrationEffect.createOneShot(duration, amplitude))\n\
     \x20   } else {\n\
     \x20     vibrator.vibrate(duration)\n\
     \x20   }\n\
     \x20 }\n\n\
     \x20 private fun vibrate(vibrator: Vibrator, pattern: LongArray, repeat: Int) {\n\
     \x20   if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {\n\
     \x20     vibrator.vibrate(VibrationEffect.createWaveform(pattern, repeat))\n\
     \x20   } else {\n\
     \x20     vibrator.vibrate(pattern, repeat)\n\
     \x20   }\n\
     \x20 }\n\
     }\n"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAPTICS: &str = include_str!("../../../packages/modules/haptics/spec/haptics.spec.ts");
    const SECURE: &str =
        include_str!("../../../packages/modules/secure-store/spec/secure-store.spec.ts");

    #[test]
    fn parses_haptics() {
        let spec = compile(HAPTICS).expect("haptics spec should compile");
        assert_eq!(spec.module, "haptics");
        assert_eq!(spec.class, Class::B);
        assert_eq!(spec.platforms, vec![Platform::Ios, Platform::Android]);
        assert_eq!(spec.methods.len(), 4);
        assert_eq!(spec.methods[0].name, "impact");
        assert_eq!(spec.methods[0].thread, Thread::Main);
        assert!(!spec.methods[0].is_async);
        assert!(spec.methods[3].is_async);
        assert_eq!(spec.methods[3].thread, Thread::Js);
    }

    #[test]
    fn parses_secure_store() {
        let spec = compile(SECURE).expect("secure-store spec should compile");
        assert_eq!(spec.module, "secure-store");
        assert_eq!(spec.class, Class::A);
        assert_eq!(spec.methods.len(), 5);
        assert!(!spec.methods[0].is_async);
        assert_eq!(spec.methods[0].name, "isAvailable");
        assert!(spec.methods[1..].iter().all(|m| m.is_async));
        assert_eq!(spec.methods[2].return_type, "Promise<string | null>");
    }

    #[test]
    fn emits_nitro_and_lynx_files() {
        let spec = compile(HAPTICS).unwrap();
        let emitted = emit(&spec);
        let paths: Vec<&str> = emitted.files.iter().map(|(p, _)| p.as_str()).collect();
        assert!(paths.contains(&"nitro/HapticsModule.nitro.ts"));
        assert!(paths.contains(&"nitro.json"));
        assert!(paths.contains(&"types/index.d.ts"));
        assert!(paths.contains(&"lynx.lib.json"));

        let nitro = &emitted
            .files
            .iter()
            .find(|(p, _)| p == "nitro.json")
            .unwrap()
            .1;
        assert!(nitro.contains("\"cxxNamespace\": [\"strata\", \"haptics\"]"));
        assert!(nitro.contains("\"implementationClassName\": \"HybridHapticsModule\""));
        assert!(nitro.contains("StrataHaptics"));

        let nitro_spec = &emitted
            .files
            .iter()
            .find(|(p, _)| p == "nitro/HapticsModule.nitro.ts")
            .unwrap()
            .1;
        assert!(nitro_spec.contains(
            "export type HapticsImpactStyle = 'light' | 'medium' | 'heavy' | 'rigid' | 'soft';"
        ));
        assert!(nitro_spec.contains("impact(style: HapticsImpactStyle): void;"));
        assert!(nitro_spec.contains("notification(kind: HapticsNotificationKind): void;"));

        let types = &emitted
            .files
            .iter()
            .find(|(p, _)| p == "types/index.d.ts")
            .unwrap()
            .1;
        assert!(types.contains("export declare class HapticsModule"));
        assert!(types.contains("impact(style: string): void;"));
        assert!(types.contains("supportsHaptics(): Promise<boolean>;"));
    }

    #[test]
    fn emits_native_package_manifest_override() {
        let source = "/** @module matrix @platforms ios,android @class B @native-package com.lynxpo.matrix */\nexport interface MatrixSpec {\n  /** @thread js @sync */\n  foo(): void;\n}\n";
        let spec = compile(source).unwrap();
        let emitted = emit(&spec);
        let lib = emitted_file(&emitted, "lynx.lib.json");
        assert!(lib.contains("\"name\": \"com.lynxpo.matrix\""));
        assert!(lib.contains("\"packageName\": \"com.lynxpo.matrix\""));
    }

    #[test]
    fn rejects_invalid_native_package() {
        let source = "/** @module x @platforms ios @class B @native-package com..x */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): void;\n}\n";
        let errors = compile(source).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|d| d.message.contains("invalid `@native-package com..x`"))
        );
    }

    fn emitted_file<'a>(emitted: &'a Emitted, path: &str) -> &'a str {
        &emitted
            .files
            .iter()
            .find(|(candidate, _)| candidate == path)
            .unwrap_or_else(|| panic!("missing {path}"))
            .1
    }

    #[test]
    fn emits_lynx_and_nitro_facades() {
        let spec = compile(HAPTICS).unwrap();
        let emitted = emit(&spec);

        let lynx = emitted_file(&emitted, "facade/lynx.ts");
        assert!(lynx.contains("export const haptics: Haptics = {"));
        assert!(lynx.contains("impact(style: string): void;"));
        assert!(lynx.contains("impact: (style) => native.impact(style),"));
        assert!(lynx.contains("const native = NativeModules.HapticsModule as Haptics;"));
        assert!(lynx.contains("supportsHaptics(): Promise<boolean>;"));

        let nitro = emitted_file(&emitted, "facade/nitro.ts");
        assert!(nitro.contains("NitroModules.createHybridObject<HapticsModule>('HapticsModule')"));

        let exports = emitted_file(&emitted, "facade/exports.json");
        assert!(exports.contains("\"strata:lynx\": \"./facade/lynx.ts\""));
        assert!(exports.contains("\"strata:nitro\": \"./facade/nitro.ts\""));
        assert!(!exports.contains("\"default\""));
    }

    #[test]
    fn secure_store_facade_preserves_nullable_return() {
        let spec = compile(SECURE).unwrap();
        let emitted = emit(&spec);
        let lynx = emitted_file(&emitted, "facade/lynx.ts");
        assert!(lynx.contains("getItemAsync(key: string): Promise<string | null>;"));
        assert!(lynx.contains("export const secureStore: SecureStore = {"));
    }

    #[test]
    fn emits_haptics_lynx_glue() {
        let spec = compile(HAPTICS).unwrap();
        let emitted = emit(&spec);

        let header = emitted_file(&emitted, "glue/ios/HapticsModule.h");
        assert!(header.contains("@LynxNativeModule(\"HapticsModule\")"));
        assert!(header.contains("@interface HapticsModule : NSObject <HapticsModuleSpec>"));

        let implementation = emitted_file(&emitted, "glue/ios/HapticsModule.m");
        assert!(implementation.contains("- (void)impact:(NSString *)style"));
        assert!(implementation.contains("UIImpactFeedbackStyleRigid"));
        assert!(implementation.contains("UINotificationFeedbackTypeError"));
        assert!(implementation.contains("methodLookup"));

        let java = emitted_file(
            &emitted,
            "glue/android/com/strata/haptics/HapticsModule.java",
        );
        assert!(java.contains("public class HapticsModule extends HapticsModuleSpec"));
        assert!(java.contains("public Object supportsHaptics()"));
        assert!(java.contains("VibrationEffect.createOneShot"));

        let swift = emitted_file(&emitted, "glue/nitro/HybridHapticsModule.swift");
        assert!(swift.contains("final class HybridHapticsModule: HybridHapticsModuleSpec"));
        assert!(swift.contains("Promise.resolved(withResult: true)"));

        let kotlin = emitted_file(&emitted, "glue/nitro/HybridHapticsModule.kt");
        assert!(kotlin.contains("class HybridHapticsModule : HybridHapticsModuleSpec()"));
        assert!(kotlin.contains("NitroModules.applicationContext"));
        assert!(kotlin.contains("Promise.resolved(true)"));
    }

    #[test]
    fn emits_secure_store_glue() {
        let spec = compile(SECURE).unwrap();
        let emitted = emit(&spec);

        let header = emitted_file(&emitted, "glue/ios/SecureStoreModule.h");
        assert!(header.contains("@LynxNativeModule(\"SecureStoreModule\")"));
        assert!(header.contains("<SecureStoreModuleSpec>"));

        let implementation = emitted_file(&emitted, "glue/ios/SecureStoreModule.m");
        assert!(implementation.contains("strata_secure_store_seal"));
        assert!(implementation.contains("SecItemAdd"));
        assert!(implementation.contains("kSecAttrAccessibleAfterFirstUnlock"));

        let swift = emitted_file(&emitted, "glue/nitro/HybridSecureStoreModule.swift");
        assert!(swift.contains("import StrataSecureStoreCore"));
        assert!(
            swift.contains("func setItemAsync(key: String, value: String) throws -> Promise<Void>")
        );
        assert!(swift.contains("Promise<Void>.resolved(withResult: ())"));

        let bridge = emitted_file(
            &emitted,
            "glue/android/com/strata/securestore/SecureStoreBridge.java",
        );
        assert!(bridge.contains("System.loadLibrary(\"strata_m_secure_store\")"));
        assert!(bridge.contains("native byte[] seal"));

        let store = emitted_file(
            &emitted,
            "glue/android/com/strata/securestore/SecureStoreStore.java",
        );
        assert!(store.contains("AndroidKeyStore"));
        assert!(store.contains("SecureStoreBridge.seal"));

        let module = emitted_file(
            &emitted,
            "glue/android/com/strata/securestore/SecureStoreModule.java",
        );
        assert!(module.contains("extends SecureStoreModuleSpec"));

        let kotlin = emitted_file(&emitted, "glue/nitro/HybridSecureStoreModule.kt");
        assert!(kotlin.contains(": HybridSecureStoreModuleSpec()"));
        assert!(kotlin.contains("Variant_NullType_String.Second(value)"));
    }

    #[test]
    fn haptics_does_not_get_secure_store_glue() {
        let spec = compile(HAPTICS).unwrap();
        let emitted = emit(&spec);
        assert!(
            !emitted
                .files
                .iter()
                .any(|(path, _)| path.contains("SecureStore"))
        );
    }

    #[test]
    fn lynx_facade_resolves_async_methods() {
        let spec = compile(SECURE).unwrap();
        let emitted = emit(&spec);
        let lynx = emitted_file(&emitted, "facade/lynx.ts");
        assert!(lynx.contains(
            "setItemAsync: (key, value) => Promise.resolve(native.setItemAsync(key, value)),"
        ));
    }

    #[test]
    fn widens_literal_union_but_preserves_null() {
        assert_eq!(widen_union("'a' | 'b'"), "string");
        assert_eq!(widen_union("'a' | 'b' | null"), "string | null");
        assert_eq!(widen_union("string"), "string");
    }

    #[test]
    fn rejects_generic_method_without_panic() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo<T>(a: T): void;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(err.iter().any(|d| d.message.contains("generic")));
        let rendered = err[0].render(source);
        assert!(rendered.contains(':'));
    }

    #[test]
    fn accepts_extended_value_types() {
        let source = "/** @module x @platforms ios,android @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  record(): Record<string, unknown>;\n  /** @thread js @sync */\n  list(): string[];\n  /** @thread js @async */\n  payload(): Promise<Record<string, unknown> | null>;\n  /** @thread js @sync */\n  send(addresses: string[], payload: Record<string, string | null>): void;\n}\n";
        let spec = compile(source).expect("extended types should compile");
        assert_eq!(spec.methods.len(), 4);
        assert_eq!(spec.methods[0].return_type, "Record<string, unknown>");
        assert_eq!(spec.methods[1].return_type, "string[]");
        assert_eq!(
            spec.methods[2].return_type,
            "Promise<Record<string, unknown> | null>"
        );
        assert_eq!(spec.methods[3].params[0], "addresses: string[]");
    }

    #[test]
    fn rejects_unsupported_return_type() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): Map<boolean, void>;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("unsupported return type"))
        );
    }

    #[test]
    fn rejects_nested_promise() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @async */\n  foo(): Promise<Promise<string>>;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("unsupported return type"))
        );
    }

    #[test]
    fn emits_extended_types_to_both_routes() {
        let source = "/** @module x @platforms ios,android @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  record(): Record<string, unknown>;\n  /** @thread js @sync */\n  list(): string[];\n  /** @thread js @async */\n  payload(): Promise<Record<string, unknown> | null>;\n}\n";
        let spec = compile(source).unwrap();
        let emitted = emit(&spec);

        let lynx = emitted_file(&emitted, "facade/lynx.ts");
        assert!(lynx.contains("record(): Record<string, unknown>;"));
        assert!(lynx.contains("list(): string[];"));
        assert!(lynx.contains("payload(): Promise<Record<string, unknown> | null>;"));

        let types = emitted_file(&emitted, "types/index.d.ts");
        assert!(types.contains("record(): Record<string, unknown>;"));
        assert!(types.contains("list(): string[];"));
        assert!(types.contains("payload(): Promise<any>;"));

        let nitro = emitted_file(&emitted, "nitro/XModule.nitro.ts");
        assert!(nitro.contains("record(): Record<string, string | number | boolean | null>;"));
        assert!(nitro.contains("list(): string[];"));
        assert!(nitro.contains(
            "payload(): Promise<Record<string, string | number | boolean | null> | null>;"
        ));

        let contract = emitted_file(&emitted, "contract/x.contract.test.ts");
        assert!(contract.contains("native.record = vi.fn().mockReturnValue({});"));
        assert!(contract.contains("native.list = vi.fn().mockReturnValue([]);"));
        assert!(contract.contains("native.payload = vi.fn().mockReturnValue({});"));
    }

    #[test]
    fn contract_samples_support_extended_types() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  record(): Record<string, unknown>;\n  /** @thread js @sync */\n  list(): string[];\n  /** @thread js @sync */\n  opaque(): unknown;\n}\n";
        let spec = compile(source).unwrap();
        let emitted = emit(&spec);
        let contract = emitted_file(&emitted, "contract/x.contract.test.ts");
        assert!(contract.contains("native.record = vi.fn().mockReturnValue({});"));
        assert!(contract.contains("native.list = vi.fn().mockReturnValue([]);"));
        assert!(contract.contains("native.opaque = vi.fn().mockReturnValue('value');"));
    }

    #[test]
    fn emits_contract_demo_and_registry_row() {
        let spec = compile(HAPTICS).unwrap();
        let emitted = emit(&spec);

        let contract = emitted_file(&emitted, "contract/haptics.contract.test.ts");
        assert!(contract.contains("describe('HapticsModule contract'"));
        assert!(contract.contains("import { haptics as lynx } from '../facade/lynx';"));
        assert!(contract.contains("import { haptics as nitro } from '../facade/nitro';"));
        assert!(contract.contains("native.impact = vi.fn().mockReturnValue(undefined);"));
        assert!(contract.contains("await lynx.supportsHaptics()"));

        let demo = emitted_file(&emitted, "demo/haptics.demo.ts");
        assert!(demo.contains("module: 'haptics'"));
        assert!(demo.contains("{ name: 'impact', args: ['light'], async: false }"));

        let registry = emitted_file(&emitted, "demo/registry-entry.json");
        assert!(registry.contains("\"pkg\": \"haptics\""));
        assert!(registry.contains("\"key\": \"HapticsModule\""));
    }

    #[test]
    fn collects_multiple_permissions() {
        let source = "/** @module x @platforms ios,android @class B */\nexport interface XSpec {\n  /** @thread main @sync @permission android:android.permission.CAMERA ios:NSCameraUsageDescription */\n  open(): void;\n}\n";
        let spec = compile(source).expect("spec should compile");
        assert_eq!(
            spec.methods[0].permissions,
            vec![
                "android:android.permission.CAMERA",
                "ios:NSCameraUsageDescription"
            ]
        );
    }

    #[test]
    fn rejects_unknown_annotation() {
        let source = "/** @module x @platforms ios @class B @nope */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): void;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("unknown annotation `@nope`"))
        );
    }

    #[test]
    fn rejects_duplicate_method() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): void;\n  /** @thread js @sync */\n  foo(): void;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("duplicate method `foo`"))
        );
    }

    #[test]
    fn rejects_invalid_permission() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread main @sync @permission camera */\n  open(): void;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("invalid `@permission"))
        );
    }

    #[test]
    fn emits_view_skeleton_and_registration() {
        let source = "/** @module gradient @platforms ios,android @class C @view StrataGradientView */\nexport interface GradientViewSpec {\n  colors: string[];\n  angle: number;\n  animated: boolean;\n  mode: 'linear' | 'radial';\n  label?: string;\n  tintColor: string;\n  backgroundColor: string;\n}\n";
        let spec = compile(source).expect("view spec should compile");
        let view = spec.view.as_ref().expect("view metadata");
        assert_eq!(view.element, "StrataGradientView");
        assert_eq!(view.props.len(), 7);

        let emitted = emit(&spec);
        let swift = emitted_file(&emitted, "view/StrataGradientView.swift");
        assert!(swift.contains("public final class StrataGradientView: UIView"));
        assert!(swift.contains("public var colors: [String] = []"));
        assert!(swift.contains("public var label: String? = nil"));
        // UIView owns tintColor/backgroundColor as UIColor?; the skeleton must not redeclare them.
        assert!(swift.contains("public var tintColorValue: String = \"\""));
        assert!(!swift.contains("public var tintColor:"));
        assert!(swift.contains("public var backgroundColorValue: String = \"\""));
        assert!(!swift.contains("public var backgroundColor:"));

        let kotlin = emitted_file(&emitted, "view/StrataGradientView.kt");
        assert!(kotlin.contains("package com.strata.gradient"));
        assert!(kotlin.contains("var colors: List<String> = emptyList()"));
        assert!(kotlin.contains("var label: String? = null"));

        let registration = emitted_file(&emitted, "view/registration.json");
        assert!(registration.contains("\"element\": \"strata-gradient-view\""));
        assert!(registration.contains("\"props\""));

        let docs = emitted_file(&emitted, "docs/gradient.md");
        assert!(docs.contains("# `gradient` view"));
        assert!(docs.contains("## Props"));
        assert!(docs.contains("`tintColor`"));
    }

    #[test]
    fn emits_linear_gradient_rendering_template() {
        let source = "/** @module view-linear-gradient @platforms ios,android @class C @view StrataLinearGradientView */\nexport interface LinearGradientViewSpec {\n  colors: string[];\n  locations: number[];\n  start: Record<string, unknown>;\n  end: Record<string, unknown>;\n}\n";
        let spec = compile(source).expect("linear-gradient view spec should compile");
        let emitted = emit(&spec);
        let swift = emitted_file(&emitted, "view/StrataLinearGradientView.swift");
        assert!(swift.contains("CAGradientLayer"));
        assert!(swift.contains("public var start: CGPoint"));
        assert!(swift.contains("static func color(fromHex"));
        let kotlin = emitted_file(&emitted, "view/StrataLinearGradientView.kt");
        assert!(kotlin.contains("GradientDrawable"));
        assert!(kotlin.contains("package com.strata.viewlineargradient"));
    }

    #[test]
    fn emits_react_hooks() {
        let source = "/** @module widget @platforms ios,android @class B */\nexport interface WidgetSpec {\n  /** @thread js @sync */\n  getBrightness(): number;\n  /** @thread js @async */\n  setBrightnessAsync(value: number): Promise<void>;\n}\n";
        let spec = compile(source).expect("widget spec should compile");
        let emitted = emit(&spec);
        let hooks = emitted_file(&emitted, "react/widget.ts");
        assert!(hooks.contains("import { useResource } from '@strata/react';"));
        assert!(hooks.contains("import { widget } from '@strata/widget';"));
        assert!(hooks.contains("export function useGetBrightness()"));
        assert!(hooks.contains("return useResource(() => widget.getBrightness(), []);"));
        assert!(hooks.contains("export function useSetBrightnessAsync(value: number)"));
        assert!(
            hooks.contains("return useResource(() => widget.setBrightnessAsync(value), [value]);")
        );
    }

    #[test]
    fn rejects_view_on_non_class_c() {
        let source = "/** @module gradient @platforms ios @class B @view StrataGradientView */\nexport interface GradientViewSpec {\n  colors: string[];\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("`@view` is only valid with `@class C`"))
        );
    }

    #[test]
    fn rejects_sync_promise_mismatch() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): Promise<void>;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(err.iter().any(|d| d.message.contains("@sync")));
    }
}
