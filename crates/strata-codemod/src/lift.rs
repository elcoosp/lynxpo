//! Lift legacy `types/index.d.ts` declarations into Strata specs.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Class, Declaration, PropertyKey, Statement};
use oxc_parser::Parser;
use oxc_span::{SourceType, Span};
use serde::Deserialize;

use crate::report::{MethodReport, ModuleReport, ParamReport, SourceReport};

pub struct LiftOptions<'a> {
    pub root: &'a Path,
    pub modules_dir: &'a Path,
    pub only: Option<&'a str>,
    pub force: bool,
}

#[derive(Debug, Deserialize)]
struct Audit {
    modules: Vec<AuditModule>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuditModule {
    name: String,
    package_name: String,
    class_guess: String,
    platforms: Vec<String>,
    methods: Vec<AuditMethod>,
}

#[derive(Debug, Deserialize)]
struct AuditMethod {
    name: String,
    #[serde(default)]
    r#async: bool,
}

struct LegacyMethod {
    name: String,
    params: Vec<String>,
    return_type: String,
    span: (u32, u32),
}

/// Lift every selected module. Existing M1 specs are preserved and skipped.
pub fn lift_modules(options: LiftOptions<'_>) -> Result<Vec<ModuleReport>, String> {
    let audit = read_audit(options.root)?;
    let mut names = Vec::new();
    let entries = std::fs::read_dir(options.modules_dir)
        .map_err(|error| format!("{}: {error}", options.modules_dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry
            .file_type()
            .map_err(|error| error.to_string())?
            .is_dir()
        {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if options.only.is_some_and(|only| only != name) {
            continue;
        }
        names.push(name);
    }
    names.sort();
    if let Some(only) = options.only {
        if !names.iter().any(|name| name == only) {
            return Err(format!("unknown module `{only}`"));
        }
    }

    let mut reports = Vec::new();
    for name in names {
        let dir = options.modules_dir.join(&name);
        let types_path = dir.join("types/index.d.ts");
        if !types_path.is_file() {
            continue;
        }
        if !options.force && dir.join("spec").join(format!("{name}.spec.ts")).is_file() {
            continue;
        }
        let module = audit
            .modules
            .iter()
            .find(|module| module.name == name)
            .ok_or_else(|| format!("{name}: missing audit/modules.json row"))?;
        reports.push(lift_module(&dir, module)?);
    }
    Ok(reports)
}

fn read_audit(root: &Path) -> Result<Audit, String> {
    let path = root.join("audit/modules.json");
    let source =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&source).map_err(|error| format!("{}: {error}", path.display()))
}

fn lift_module(dir: &Path, audit: &AuditModule) -> Result<ModuleReport, String> {
    let name = dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("module directory has no UTF-8 name")?
        .to_string();
    let types_path = dir.join("types/index.d.ts");
    let source = std::fs::read_to_string(&types_path)
        .map_err(|error| format!("{}: {error}", types_path.display()))?;
    let legacy = parse_legacy(&source)?;
    let platforms =
        manifest_platforms(&dir.join("lynx.lib.json")).unwrap_or_else(|_| audit.platforms.clone());
    let class = match audit.class_guess.as_str() {
        "A" | "B" | "C" => audit.class_guess.clone(),
        _ => "B".to_string(),
    };
    let audit_async = audit
        .methods
        .iter()
        .filter(|method| method.r#async)
        .map(|method| method.name.as_str())
        .collect::<Vec<_>>();

    let mut methods = Vec::new();
    let mut diagnostics = Vec::new();
    for method in &legacy.methods {
        let lifted = lift_method(method, audit_async.contains(&method.name.as_str()));
        if lifted.status != "mapped" {
            diagnostics.push(format!("{}: {}", method.name, lifted.reason));
        }
        methods.push(lifted);
    }

    let interface_name = format!("{}Spec", legacy.class_name.trim_end_matches("Spec"));
    let spec = render_spec(&name, &class, &platforms, &interface_name, &methods);
    if let Err(errors) = strata_codegen::compile(&spec) {
        let rendered = errors
            .iter()
            .map(|error| error.render(&spec))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!("{name}: lifted spec does not compile: {rendered}"));
    }

    Ok(ModuleReport {
        module: name,
        package_name: package_name(dir).unwrap_or_else(|| audit.package_name.clone()),
        class,
        platforms,
        interface_name,
        spec,
        source: SourceReport {
            types: types_path.display().to_string(),
            manifest: dir.join("lynx.lib.json").display().to_string(),
            facade: dir.join("src/index.ts").display().to_string(),
        },
        methods,
        diagnostics,
    })
}

struct Legacy {
    class_name: String,
    methods: Vec<LegacyMethod>,
}

fn parse_legacy(source: &str) -> Result<Legacy, String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if let Some(diagnostic) = parsed.diagnostics.first() {
        return Err(format!("types syntax error: {}", diagnostic.message));
    }
    for statement in &parsed.program.body {
        let class = match statement {
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::ClassDeclaration(class) => Some(class),
                _ => None,
            },
            Statement::ClassDeclaration(class) => Some(class),
            _ => None,
        };
        if let Some(class) = class {
            return parse_class(source, class);
        }
    }
    Err("types/index.d.ts has no class declaration".to_string())
}

fn parse_class(source: &str, class: &Class<'_>) -> Result<Legacy, String> {
    let class_name = class
        .id
        .as_ref()
        .map(|id| id.name.as_str().to_string())
        .ok_or("class has no name")?;
    let mut methods = Vec::new();
    for element in &class.body.body {
        let oxc_ast::ast::ClassElement::MethodDefinition(method) = element else {
            continue;
        };
        let PropertyKey::StaticIdentifier(key) = &method.key else {
            continue;
        };
        let return_type = method
            .value
            .return_type
            .as_ref()
            .map(|annotation| text(source, annotation.span))
            .unwrap_or("void")
            .trim()
            .strip_prefix(':')
            .unwrap_or_default()
            .trim()
            .to_string();
        let params = method
            .value
            .params
            .items
            .iter()
            .map(|param| text(source, param.span).trim().to_string())
            .collect();
        methods.push(LegacyMethod {
            name: key.name.as_str().to_string(),
            params,
            return_type,
            span: (method.span.start, method.span.end),
        });
    }
    Ok(Legacy {
        class_name,
        methods,
    })
}

fn text(source: &str, span: Span) -> &str {
    &source[span.start as usize..span.end as usize]
}

fn package_name(dir: &Path) -> Option<String> {
    let source = std::fs::read_to_string(dir.join("package.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&source).ok()?;
    value
        .get("name")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

fn manifest_platforms(path: &Path) -> Result<Vec<String>, String> {
    let source =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let value: serde_json::Value =
        serde_json::from_str(&source).map_err(|error| format!("{}: {error}", path.display()))?;
    let platforms = value
        .get("platforms")
        .and_then(serde_json::Value::as_object)
        .map(|object| object.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    Ok(platforms)
}

fn lift_method(method: &LegacyMethod, audit_async: bool) -> MethodReport {
    let mut params = Vec::new();
    let mut callback_payload = None;
    for raw in &method.params {
        let Some((name, ty)) = raw.split_once(':') else {
            params.push(ParamReport {
                legacy: raw.clone(),
                spec: raw.clone(),
                status: "needs_review".to_string(),
                reason: "parameter is not written `name: type`".to_string(),
            });
            continue;
        };
        let (name, ty) = (name.trim(), ty.trim());
        if let Some(payload) = callback_payload_type(ty) {
            callback_payload = Some(payload);
            params.push(ParamReport {
                legacy: raw.clone(),
                spec: String::new(),
                status: "mapped".to_string(),
                reason: "callback parameter becomes the Promise result".to_string(),
            });
            continue;
        }
        let (mapped, reason) = map_type(ty, name, true);
        params.push(ParamReport {
            legacy: raw.clone(),
            spec: format!("{name}: {mapped}"),
            status: if reason.contains("inferred") || reason.contains("fallback") {
                "needs_review".to_string()
            } else {
                "mapped".to_string()
            },
            reason,
        });
    }
    let legacy_return = method.return_type.clone();
    let has_callback = callback_payload.is_some();
    let (mut spec_return, mut reason) = if let Some(ref payload) = callback_payload {
        (
            format!("Promise<{}>", map_type(payload, &method.name, true).0),
            "callback converted to Promise".to_string(),
        )
    } else if let Some(inner) = promise_inner(&legacy_return) {
        let (mapped, reason) = map_type(inner, &method.name, true);
        (format!("Promise<{mapped}>"), reason)
    } else {
        map_type(&legacy_return, &method.name, true)
    };
    let is_async = spec_return.starts_with("Promise<")
        || method.name.ends_with("Async")
        || audit_async
        || has_callback;
    if is_async && !spec_return.starts_with("Promise<") {
        spec_return = if spec_return == "void" {
            "Promise<void>".to_string()
        } else {
            format!("Promise<{spec_return}>")
        };
        reason = format!("{reason}; async naming/audit evidence");
    }
    if !is_async {
        reason = format!("{reason}; no async evidence");
    }
    let status = if reason.contains("fallback") || reason.contains("inferred") {
        "needs_review"
    } else {
        "mapped"
    };
    let thread = if method.name.to_lowercase().contains("impact")
        || method.name.to_lowercase().contains("notification")
        || method.name.to_lowercase().contains("selection")
        || method.name.to_lowercase().contains("color")
        || method.name.to_lowercase().contains("orientation")
    {
        "main"
    } else {
        "js"
    };
    MethodReport {
        legacy_name: method.name.clone(),
        spec_name: method.name.clone(),
        legacy_return,
        spec_return,
        params,
        thread: thread.to_string(),
        is_async,
        status: status.to_string(),
        reason,
        span: method.span,
    }
}

fn callback_payload_type(raw: &str) -> Option<String> {
    let before = raw.split_once("=>")?.0.trim();
    let open = before.find('(')?;
    let close = before.rfind(')')?;
    let payload = before[open + 1..close].trim();
    let (_, ty) = payload.split_once(':')?;
    Some(ty.trim().to_string())
}

fn promise_inner(raw: &str) -> Option<&str> {
    raw.trim()
        .strip_prefix("Promise<")
        .and_then(|value| value.strip_suffix('>'))
}

fn map_type(raw: &str, name: &str, infer_any: bool) -> (String, String) {
    let ty = raw.trim();
    if let Some(inner) = promise_inner(ty) {
        let (mapped, reason) = map_type(inner, name, infer_any);
        return (format!("Promise<{mapped}>"), reason);
    }
    if ty == "any" || ty == "unknown" {
        if !infer_any {
            return (
                "unknown".to_string(),
                format!("nested `{ty}` preserved as `unknown`"),
            );
        }
        let inferred = infer_value(name);
        return (
            inferred.to_string(),
            format!("`{ty}` inferred as `{inferred}` from method name (fallback review required)"),
        );
    }
    if ty == "object" {
        return (
            "Record<string, unknown>".to_string(),
            "`object` widened to Record<string, unknown>".to_string(),
        );
    }
    if let Some(inner) = ty
        .strip_prefix("Record<")
        .and_then(|value| value.strip_suffix('>'))
    {
        let args = split_top_level(inner, ',');
        if args.len() == 2 {
            let key = args[0].trim();
            let (value, reason) = map_type(args[1].trim(), name, false);
            return (format!("Record<{key}, {value}>"), reason);
        }
    }
    if let Some(inner) = ty.strip_suffix("[]") {
        let (mapped, reason) = map_type(inner.trim(), name, false);
        return (format!("{mapped}[]"), reason);
    }
    if let Some(inner) = ty
        .strip_prefix("Array<")
        .and_then(|value| value.strip_suffix('>'))
    {
        let (mapped, reason) = map_type(inner.trim(), name, false);
        return (format!("{mapped}[]"), reason);
    }
    if ty.contains('|') {
        let parts = split_top_level(ty, '|');
        let mapped = parts
            .iter()
            .map(|part| map_type(part.trim(), name, false).0)
            .collect::<Vec<_>>()
            .join(" | ");
        return (mapped, "union members mapped recursively".to_string());
    }
    (ty.to_string(), "type preserved".to_string())
}

fn infer_value(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    if lower.starts_with("set")
        || lower.starts_with("delete")
        || lower.starts_with("remove")
        || lower.starts_with("clear")
        || lower.starts_with("lock")
        || lower.starts_with("unlock")
        || lower.starts_with("send")
        || lower.starts_with("share")
        || lower.starts_with("show")
        || lower.starts_with("hide")
        || lower.starts_with("write")
    {
        return "void";
    }
    if lower.starts_with("has")
        || lower.starts_with("is")
        || lower.starts_with("can")
        || lower.starts_with("supports")
        || lower.contains("available")
    {
        return "boolean";
    }
    if lower.contains("string")
        || lower.contains("text")
        || lower.contains("url")
        || lower.contains("color")
        || lower.contains("scheme")
    {
        return "string";
    }
    if lower.contains("level") || lower.contains("mode") || lower.contains("orientation") {
        return "number";
    }
    "Record<string, unknown>"
}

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

fn render_spec(
    module: &str,
    class: &str,
    platforms: &[String],
    interface_name: &str,
    methods: &[MethodReport],
) -> String {
    let platforms = platforms
        .iter()
        .filter(|platform| platform.as_str() == "ios" || platform.as_str() == "android")
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(",");
    let mut body = String::new();
    for method in methods {
        let params = method
            .params
            .iter()
            .filter(|param| !param.spec.is_empty())
            .map(|param| param.spec.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&format!(
            "  /** @thread {} @{} */\n  {}({}): {};\n",
            method.thread,
            if method.is_async { "async" } else { "sync" },
            method.spec_name,
            params,
            method.spec_return
        ));
    }
    format!(
        "/**\n * @module {module}\n * @platforms {platforms}\n * @class {class}\n *\n * Lifted from legacy types/index.d.ts. Review migration/{module}/report.json.\n */\nexport interface {interface_name} {{\n{body}}}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy(source: &str) -> Legacy {
        parse_legacy(source).expect("legacy should parse")
    }

    #[test]
    fn lifts_clipboard_types() {
        let source = "/** @lynxmodule */\nexport declare class ClipboardModule {\n  getString(): string | null;\n  hasString(): boolean;\n  getStringAsync(): any;\n  setStringAsync(text: string): any;\n  hasStringAsync(): any;\n}\n";
        let parsed = legacy(source);
        assert_eq!(parsed.class_name, "ClipboardModule");
        assert_eq!(parsed.methods.len(), 5);
        let get = lift_method(&parsed.methods[2], true);
        assert_eq!(get.spec_return, "Promise<string>");
        let set = lift_method(&parsed.methods[3], true);
        assert_eq!(set.spec_return, "Promise<void>");
        let has = lift_method(&parsed.methods[4], true);
        assert_eq!(has.spec_return, "Promise<boolean>");
    }

    #[test]
    fn converts_callback_to_promise() {
        let source = "/** @lynxmodule */\nexport declare class ImagePickerModule {\n  launchCameraAsync(cb: (result: Record<string, any>) => void): void;\n}\n";
        let parsed = legacy(source);
        let lifted = lift_method(&parsed.methods[0], false);
        assert_eq!(lifted.spec_return, "Promise<Record<string, unknown>>");
        assert!(lifted.params.iter().all(|param| param.spec.is_empty()));
    }

    #[test]
    fn preserves_array_params() {
        let source = "/** @lynxmodule */\nexport declare class Sms {\n  sendSMS(addresses: string[], message: string): void;\n}\n";
        let parsed = legacy(source);
        let lifted = lift_method(&parsed.methods[0], false);
        assert_eq!(lifted.params[0].spec, "addresses: string[]");
        assert_eq!(lifted.spec_return, "void");
    }
}
