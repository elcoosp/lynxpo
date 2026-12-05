//! `strata-codegen` v0 — the M1 spike compiler.
//!
//! Parses one restricted-TypeScript spec (`spec/<module>.spec.ts`) with
//! [`oxc_parser`], validates it against the Strata restricted subset with
//! spanned diagnostics (zero panics), and emits:
//! - a typed [`ModuleSpec`] IR (JSON),
//! - a Nitro classic spec (`<Module>.nitro.ts`) + `nitro.json`,
//! - Lynx autolink inputs (`types/index.d.ts` + `lynx.lib.json`).
//!
//! Later milestones (M2) add the remaining generators (Rust glue, Swift/Kotlin
//! glue, facade, contract tests, demo) and byte-idempotency. M1 only needs the
//! two spike modules (haptics, secure-store).

#![deny(clippy::all)]
#![deny(unsafe_op_in_unsafe_fn)]

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, PropertyKey, Statement, TSInterfaceDeclaration, TSSignature};
use oxc_parser::Parser;
use oxc_span::{SourceType, Span};
use serde::{Deserialize, Serialize};

mod glue_secure_store;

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

/// The validated spec IR for one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSpec {
    pub module: String,
    pub interface_name: String,
    pub platforms: Vec<Platform>,
    pub class: Class,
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
                message: format!("syntax error: {d:?}"),
                span: (0, 0),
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
    let module = annotation_value(interface_doc, "module");
    let platforms_raw = annotation_value(interface_doc, "platforms");
    let class_raw = annotation_value(interface_doc, "class");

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

    let mut methods = Vec::new();
    for member in &iface.body.body {
        let TSSignature::TSMethodSignature(method) = member else {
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
                     string, number, null, string-literal unions, and Promise<…> of those"
                ),
                return_type.span,
            ));
            continue;
        }

        let doc = doc_before(source, comments, method.span.start).unwrap_or_default();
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
                            "unsupported parameter type `{}` in `{name}`; allowed: void, \
                             boolean, string, number, null, string-literal unions, and \
                             unions with null",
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

        methods.push(MethodSpec {
            name,
            params,
            return_type: return_text,
            signature: text(source, method.span).trim().to_string(),
            thread,
            is_async: promises,
            hot: has_annotation(doc, "hot"),
            permissions: annotation_values(doc, "permission"),
        });
    }

    if methods.is_empty() {
        diagnostics.push(Diagnostic::at(
            "spec must declare at least one method",
            iface.span,
        ));
    }

    match (module, class) {
        (Some(module), Some(class)) if diagnostics.is_empty() => Ok(ModuleSpec {
            module,
            interface_name: iface.id.name.as_str().to_string(),
            platforms,
            class,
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
    let mut tokens = doc.split_whitespace();
    while let Some(token) = tokens.next() {
        if token == needle {
            if let Some(value) = tokens.next() {
                out.push(value.to_string());
            }
        }
    }
    out
}

fn valid_return_type(raw: &str) -> bool {
    let text = raw.trim();
    if let Some(inner) = text
        .strip_prefix("Promise<")
        .and_then(|s| s.strip_suffix('>'))
    {
        return valid_atom_union(inner);
    }
    valid_atom_union(text)
}

fn valid_atom_union(raw: &str) -> bool {
    !raw.is_empty()
        && raw.split('|').all(|part| {
            let part = part.trim();
            matches!(part, "void" | "boolean" | "string" | "number" | "null")
                || (part.len() >= 2
                    && ((part.starts_with('\'') && part.ends_with('\''))
                        || (part.starts_with('"') && part.ends_with('"'))))
        })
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

fn render_lynx_facade(spec: &ModuleSpec, base: &str) -> String {
    let module_name = format!("{base}Module");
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
                if !aliases.iter().any(|(existing, _)| existing == &alias) {
                    aliases.push((alias.clone(), ty.to_string()));
                }
                rendered.push(format!("{name}: {alias}"));
            } else {
                rendered.push(format!("{name}: {ty}"));
            }
        }
        body.push_str(&format!(
            "  {}({}): {};\n",
            method.name,
            rendered.join(", "),
            method.return_type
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

fn render_nitro_json(spec: &ModuleSpec) -> String {
    let base = pascal(&spec.module);
    let namespace = snake(&spec.module);
    format!(
        "{{\n  \"$schema\": \"https://nitro.margelo.com/nitro.schema.json\",\n  \"cxxNamespace\": [\"strata\", \"{namespace}\"],\n  \"ios\": {{ \"iosModuleName\": \"Strata{pascal}\" }},\n  \"android\": {{ \"androidNamespace\": [\"strata\", \"{namespace}\"], \"androidCxxLibName\": \"strata_{namespace}\" }},\n  \"autolinking\": {{}},\n  \"ignorePaths\": [\"**/node_modules\"]\n}}\n",
        namespace = namespace,
        pascal = base,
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
                .map(|param| lynx_param(param))
                .collect::<Vec<_>>()
                .join(", "),
        );
        body.push_str("): any;\n");
    }
    format!(
        "// @generated by strata-codegen v0. Do not edit.\n\
         /** @lynxmodule */\n\
         export declare class {base} {{\n{body}}}\n"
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
    let package = format!("com.strata.{}", spec.module.replace('-', ""));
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
}

fn render_haptics_objc_header() -> String {
    "// @generated by strata-codegen v0. Do not edit.\n\
     #import <Foundation/Foundation.h>\n\
     #import \"HapticsSpec.h\"\n\n\
     NS_ASSUME_NONNULL_BEGIN\n\n\
     /// Thin OS-API shim implementing the generated Lynx spec protocol.\n\
     @LynxNativeModule(\"HapticsModule\")\n\
     @interface HapticsModule : NSObject <HapticsSpec>\n\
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
     - (id)impact:(NSString *)style {\n\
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
     \x20 return nil;\n\
     }\n\n\
     - (id)notification:(NSString *)kind {\n\
     \x20 UINotificationFeedbackType mapped = UINotificationFeedbackTypeSuccess;\n\
     \x20 if ([kind isEqualToString:@\"warning\"]) {\n\
     \x20   mapped = UINotificationFeedbackTypeWarning;\n\
     \x20 } else if ([kind isEqualToString:@\"error\"]) {\n\
     \x20   mapped = UINotificationFeedbackTypeError;\n\
     \x20 }\n\
     \x20 UINotificationFeedbackGenerator *generator = [[UINotificationFeedbackGenerator alloc] init];\n\
     \x20 [generator prepare];\n\
     \x20 [generator notificationOccurred:mapped];\n\
     \x20 return nil;\n\
     }\n\n\
     - (id)selection {\n\
     \x20 UISelectionFeedbackGenerator *generator = [[UISelectionFeedbackGenerator alloc] init];\n\
     \x20 [generator prepare];\n\
     \x20 [generator selectionChanged];\n\
     \x20 return nil;\n\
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
     import com.strata.haptics.generated.HapticsSpec;\n\n\
     @LynxNativeModule(name = \"HapticsModule\")\n\
     public class HapticsModule extends HapticsSpec {\n\
     \x20 public HapticsModule(LynxContext context) {\n\
     \x20   super(context);\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public Object impact(String style) {\n\
     \x20   Vibrator vibrator = vibrator();\n\
     \x20   if (vibrator == null) {\n\
     \x20     return null;\n\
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
     \x20   return null;\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public Object notification(String kind) {\n\
     \x20   Vibrator vibrator = vibrator();\n\
     \x20   if (vibrator == null) {\n\
     \x20     return null;\n\
     \x20   }\n\
     \x20   if (\"warning\".equals(kind)) {\n\
     \x20     vibrate(vibrator, new long[] {0, 30, 60, 30, 60, 30}, -1);\n\
     \x20   } else if (\"error\".equals(kind)) {\n\
     \x20     vibrate(vibrator, new long[] {0, 40, 50, 40, 50, 40}, -1);\n\
     \x20   } else {\n\
     \x20     vibrate(vibrator, new long[] {0, 30, 60, 30}, -1);\n\
     \x20   }\n\
     \x20   return null;\n\
     \x20 }\n\n\
     \x20 @Override\n\
     \x20 public Object selection() {\n\
     \x20   Vibrator vibrator = vibrator();\n\
     \x20   if (vibrator == null) {\n\
     \x20     return null;\n\
     \x20   }\n\
     \x20   vibrate(vibrator, 15, 40);\n\
     \x20   return null;\n\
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
     package com.strata.haptics\n\n\
     import android.content.Context\n\
     import android.os.Build\n\
     import android.os.VibrationEffect\n\
     import android.os.Vibrator\n\
     import com.margelo.nitro.core.Promise\n\
     import com.margelo.nitro.strata.haptics.HapticsImpactStyle\n\
     import com.margelo.nitro.strata.haptics.HapticsNotificationKind\n\
     import com.margelo.nitro.strata.haptics.HybridHapticsModuleSpec\n\n\
     class HybridHapticsModule(private val context: Context) : HybridHapticsModuleSpec() {\n\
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
     \x20   context.getSystemService(Context.VIBRATOR_SERVICE) as? Vibrator\n\n\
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
        assert_eq!(spec.methods.len(), 4);
        assert!(spec.methods.iter().all(|m| m.is_async));
        assert_eq!(spec.methods[1].return_type, "Promise<string | null>");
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
        assert!(types.contains("export declare class Haptics"));
        assert!(types.contains("impact(style: string): any;"));
        assert!(types.contains("supportsHaptics(): any;"));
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
        assert!(lynx.contains("getItem(key: string): Promise<string | null>;"));
        assert!(lynx.contains("export const secureStore: SecureStore = {"));
    }

    #[test]
    fn emits_haptics_lynx_glue() {
        let spec = compile(HAPTICS).unwrap();
        let emitted = emit(&spec);

        let header = emitted_file(&emitted, "glue/ios/HapticsModule.h");
        assert!(header.contains("@LynxNativeModule(\"HapticsModule\")"));
        assert!(header.contains("@interface HapticsModule : NSObject <HapticsSpec>"));

        let implementation = emitted_file(&emitted, "glue/ios/HapticsModule.m");
        assert!(implementation.contains("- (id)impact:(NSString *)style"));
        assert!(implementation.contains("UIImpactFeedbackStyleRigid"));
        assert!(implementation.contains("UINotificationFeedbackTypeError"));
        assert!(implementation.contains("methodLookup"));

        let java = emitted_file(
            &emitted,
            "glue/android/com/strata/haptics/HapticsModule.java",
        );
        assert!(java.contains("public class HapticsModule extends HapticsSpec"));
        assert!(java.contains("public Object supportsHaptics()"));
        assert!(java.contains("VibrationEffect.createOneShot"));

        let swift = emitted_file(&emitted, "glue/nitro/HybridHapticsModule.swift");
        assert!(swift.contains("final class HybridHapticsModule: HybridHapticsModuleSpec"));
        assert!(swift.contains("Promise.resolved(withResult: true)"));

        let kotlin = emitted_file(&emitted, "glue/nitro/HybridHapticsModule.kt");
        assert!(kotlin.contains(
            "class HybridHapticsModule(private val context: Context) : HybridHapticsModuleSpec()"
        ));
        assert!(kotlin.contains("Promise.resolved(true)"));
    }

    #[test]
    fn emits_secure_store_glue() {
        let spec = compile(SECURE).unwrap();
        let emitted = emit(&spec);

        let header = emitted_file(&emitted, "glue/ios/SecureStoreModule.h");
        assert!(header.contains("@LynxNativeModule(\"SecureStoreModule\")"));
        assert!(header.contains("<SecureStoreSpec>"));

        let implementation = emitted_file(&emitted, "glue/ios/SecureStoreModule.m");
        assert!(implementation.contains("strata_secure_store_seal"));
        assert!(implementation.contains("SecItemAdd"));
        assert!(implementation.contains("kSecAttrAccessibleAfterFirstUnlock"));

        let swift = emitted_file(&emitted, "glue/nitro/HybridSecureStoreModule.swift");
        assert!(swift.contains("import StrataSecureStore"));
        assert!(swift.contains("func setItem(key: String, value: String) throws -> Promise<Void>"));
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
        assert!(module.contains("extends SecureStoreSpec"));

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
        assert!(
            lynx.contains("setItem: (key, value) => Promise.resolve(native.setItem(key, value)),")
        );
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
    fn rejects_unsupported_return_type() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): Record<string, any>;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(
            err.iter()
                .any(|d| d.message.contains("unsupported return type"))
        );
    }

    #[test]
    fn rejects_sync_promise_mismatch() {
        let source = "/** @module x @platforms ios @class B */\nexport interface XSpec {\n  /** @thread js @sync */\n  foo(): Promise<void>;\n}\n";
        let err = compile(source).unwrap_err();
        assert!(err.iter().any(|d| d.message.contains("@sync")));
    }
}
