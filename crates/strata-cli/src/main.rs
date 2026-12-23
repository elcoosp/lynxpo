//! `strata` CLI (M6): one binary over the compiler crates.
//!
//! ```text
//! strata generate [--root <dir>] [--module <name>] [--check]
//! strata migrate  [--root <dir>] [--module <name>] [--force]
//! strata prebuild [--root <dir>] [--config <path>] [--out <dir>] [--check]
//! strata routes   [--root <dir>] [--app <dir>] [--out <dir>] [--check]
//! strata doctor   [--root <dir>]
//! strata go       [--root <dir>] [--config <path>] [--out <dir>] [--check]
//! ```
//!
//! `generate` writes (or with `--check`, verifies) the golden fixtures
//! under `crates/strata-codegen/tests/golden/<module>/`, exactly like
//! `strata-codegen generate --all`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Default)]
struct Options {
    root: PathBuf,
    config: Option<PathBuf>,
    out: Option<PathBuf>,
    app: Option<PathBuf>,
    module: Option<String>,
    check: bool,
    force: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        usage();
        return ExitCode::from(2);
    };
    let options = match parse_options(&args[1..]) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("strata: {error}");
            usage();
            return ExitCode::from(2);
        }
    };
    let root = if options.root.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        options.root.clone()
    };

    let result: Result<String, String> = match command.as_str() {
        "generate" | "gen" => cmd_generate(&root, &options),
        "migrate" => cmd_migrate(&root, &options),
        "prebuild" => cmd_prebuild(&root, &options),
        "routes" => cmd_routes(&root, &options),
        "doctor" => cmd_doctor(&root),
        "go" => cmd_go(&root, &options),
        other => {
            eprintln!("strata: unknown command `{other}`");
            usage();
            return ExitCode::from(2);
        }
    };

    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() {
    eprintln!(
        "usage:\n  strata generate [--root <dir>] [--module <name>] [--check]\n  \
         strata migrate  [--root <dir>] [--module <name>] [--force]\n  \
         strata prebuild [--root <dir>] [--config <path>] [--out <dir>] [--check]\n  \
         strata routes   [--root <dir>] [--app <dir>] [--out <dir>] [--check]\n  \
         strata doctor   [--root <dir>]\n  \
         strata go       [--root <dir>] [--config <path>] [--out <dir>] [--check]"
    );
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--root" | "--config" | "--out" | "--app" | "--module" => {
                let flag = args[index].clone();
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| format!("{flag} requires a value"))?
                    .clone();
                match flag.as_str() {
                    "--root" => options.root = PathBuf::from(value),
                    "--config" => options.config = Some(PathBuf::from(value)),
                    "--out" => options.out = Some(PathBuf::from(value)),
                    "--app" => options.app = Some(PathBuf::from(value)),
                    "--module" => options.module = Some(value),
                    _ => unreachable!("flag matched above"),
                }
            }
            "--check" => options.check = true,
            "--force" => options.force = true,
            "-h" | "--help" | "help" => return Err("help".to_string()),
            other => return Err(format!("unknown argument `{other}`")),
        }
        index += 1;
    }
    Ok(options)
}

fn discover_specs(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if matches!(name.as_str(), "node_modules" | "build" | ".turbo" | "dist") {
                    continue;
                }
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "ts")
                && path
                    .file_name()
                    .and_then(std::ffi::OsStr::to_str)
                    .is_some_and(|name| name.ends_with(".spec.ts"))
                && path
                    .parent()
                    .and_then(Path::file_name)
                    .is_some_and(|name| name == "spec")
            {
                out.push(path);
            }
        }
    }
    let mut specs = Vec::new();
    walk(&root.join("packages"), &mut specs);
    specs.sort();
    specs
}

fn cmd_generate(root: &Path, options: &Options) -> Result<String, String> {
    let golden = root.join("crates/strata-codegen/tests/golden");
    let mut specs = discover_specs(root);
    if let Some(module) = &options.module {
        specs.retain(|path| {
            path.parent()
                .and_then(Path::parent)
                .and_then(Path::file_name)
                .is_some_and(|name| name == module.as_str())
                || path
                    .file_stem()
                    .is_some_and(|stem| stem.to_string_lossy().starts_with(module.as_str()))
        });
    }
    if specs.is_empty() {
        return Err(format!(
            "strata generate: no specs found under {}",
            root.join("packages").display()
        ));
    }

    let mut failures = 0_usize;
    for spec_path in &specs {
        let source = std::fs::read_to_string(spec_path)
            .map_err(|error| format!("{}: {error}", spec_path.display()))?;
        let spec = match strata_codegen::compile(&source) {
            Ok(spec) => spec,
            Err(diagnostics) => {
                failures += 1;
                for diagnostic in &diagnostics {
                    eprintln!(
                        "{}:{}:{}: {}",
                        spec_path.display(),
                        diagnostic.span.0,
                        diagnostic.span.1,
                        diagnostic.message
                    );
                }
                continue;
            }
        };
        let emitted = strata_codegen::emit(&spec);
        let module_out = golden.join(&spec.module);
        if options.check {
            for (relative, content) in &emitted.files {
                let committed =
                    std::fs::read_to_string(module_out.join(relative)).unwrap_or_default();
                if committed != *content {
                    failures += 1;
                    eprintln!(
                        "strata generate --check: drifted {}/{}",
                        spec.module, relative
                    );
                }
            }
        } else {
            for (relative, content) in &emitted.files {
                let path = module_out.join(relative);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|error| format!("{}: {error}", parent.display()))?;
                }
                std::fs::write(&path, content)
                    .map_err(|error| format!("{}: {error}", path.display()))?;
            }
        }
    }

    if failures > 0 {
        return Err(format!(
            "strata generate: {failures} issue(s) across {} module(s)",
            specs.len()
        ));
    }
    Ok(format!(
        "strata generate: {} {} module(s) {}",
        if options.check { "checked" } else { "emitted" },
        specs.len(),
        if options.check {
            "are up to date"
        } else {
            "to golden fixtures"
        }
    ))
}

fn cmd_migrate(root: &Path, options: &Options) -> Result<String, String> {
    let modules_dir = root.join("packages/modules");
    let reports = strata_codemod::lift::lift_modules(strata_codemod::lift::LiftOptions {
        root,
        modules_dir: &modules_dir,
        only: options.module.as_deref(),
        force: options.force,
    })
    .map_err(|error| error.to_string())?;

    for report in &reports {
        let spec_dir = modules_dir.join(&report.module).join("spec");
        std::fs::create_dir_all(&spec_dir)
            .map_err(|error| format!("{}: {error}", spec_dir.display()))?;
        std::fs::write(
            spec_dir.join(format!("{}.spec.ts", report.module)),
            &report.spec,
        )
        .map_err(|error| error.to_string())?;
        let migration_dir = root.join("migration").join(&report.module);
        std::fs::create_dir_all(&migration_dir)
            .map_err(|error| format!("{}: {error}", migration_dir.display()))?;
        let report_json =
            serde_json::to_string_pretty(report).map_err(|error| error.to_string())?;
        std::fs::write(
            migration_dir.join("report.json"),
            format!("{report_json}\n"),
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(format!(
        "strata migrate: wrote {} spec/report pair(s)",
        reports.len()
    ))
}

fn prebuild_paths(root: &Path, options: &Options) -> (PathBuf, PathBuf) {
    let config = options
        .config
        .clone()
        .unwrap_or_else(|| root.join("strata.config.json"));
    let out = options
        .out
        .clone()
        .unwrap_or_else(|| root.join("apps/prebuild"));
    (config, out)
}

fn cmd_prebuild(root: &Path, options: &Options) -> Result<String, String> {
    let (config_path, out_dir) = prebuild_paths(root, options);
    let config = strata_prebuild::Config::load(&config_path).map_err(|error| error.to_string())?;
    if options.check {
        let drifted =
            strata_prebuild::check(root, &config, &out_dir).map_err(|error| error.to_string())?;
        if drifted.is_empty() {
            Ok("strata prebuild: check clean".to_string())
        } else {
            Err(format!(
                "strata prebuild: drifted: {}",
                drifted
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    } else {
        let written = strata_prebuild::generate(root, &config, &out_dir)
            .map_err(|error| error.to_string())?;
        Ok(format!("strata prebuild: wrote {} file(s)", written.len()))
    }
}

fn routes_paths(root: &Path, options: &Options) -> (PathBuf, PathBuf) {
    let app = options
        .app
        .clone()
        .unwrap_or_else(|| root.join("apps/router-example/app"));
    let out = options
        .out
        .clone()
        .unwrap_or_else(|| root.join("apps/router-example"));
    (app, out)
}

fn cmd_routes(root: &Path, options: &Options) -> Result<String, String> {
    let (app_dir, out_dir) = routes_paths(root, options);
    if options.check {
        let drifted =
            strata_router::check(&app_dir, &out_dir).map_err(|error| error.to_string())?;
        if drifted.is_empty() {
            Ok("strata routes: check clean".to_string())
        } else {
            Err(format!("strata routes: drifted: {}", drifted.join(", ")))
        }
    } else {
        let written =
            strata_router::generate(&app_dir, &out_dir).map_err(|error| error.to_string())?;
        Ok(format!("strata routes: wrote {} file(s)", written.len()))
    }
}

/// Pin/alignment checks that need no generated state (unit-tested).
fn pin_checks(root: &Path) -> Vec<(String, bool, String)> {
    let mut checks = Vec::new();

    let pins_path = root.join("audit/PINS.json");
    let pins_detail = std::fs::read_to_string(&pins_path)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|pins| {
            pins.get("engine")?.get("lynx")?.as_str().map(|version| {
                (
                    version.starts_with("4.3."),
                    format!("engine.lynx={version} (minor-aligned 4.3.x)"),
                )
            })
        });
    checks.push(match pins_detail {
        Some((ok, detail)) => ("pins:lynx-engine".to_string(), ok, detail),
        None => (
            "pins:lynx-engine".to_string(),
            false,
            format!("missing/unreadable {}", pins_path.display()),
        ),
    });

    let read_dep = |relative: &str, dep: &str| -> Option<String> {
        let text = std::fs::read_to_string(root.join(relative)).ok()?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        json.get("devDependencies")?
            .get(dep)?
            .as_str()
            .map(str::to_string)
    };
    match read_dep("packages/playground/package.json", "typescript") {
        Some(version) => checks.push((
            "pins:typescript".to_string(),
            version == "^6.0.3",
            format!("typescript={version} (pinned ^6.0.3)"),
        )),
        None => checks.push((
            "pins:typescript".to_string(),
            false,
            "typescript devDependency not found".to_string(),
        )),
    }
    match read_dep(
        "packages/modules/sqlite/package.json",
        "react-native-nitro-modules",
    ) {
        Some(version) => checks.push((
            "pins:nitro".to_string(),
            version == "0.37.2",
            format!("react-native-nitro-modules={version} (exact pin)"),
        )),
        None => checks.push((
            "pins:nitro".to_string(),
            false,
            "nitro pin not found".to_string(),
        )),
    }
    checks
}

/// Native package for a module's Android library namespace: the
/// spec IR's `native_package` when present, else the conventional
/// `com.strata.<module-without-hyphens>`.
fn android_native_package(root: &Path, module: &str) -> String {
    let ir_path = root
        .join("packages/modules")
        .join(module)
        .join("spec.ir.json");
    if let Ok(text) = std::fs::read_to_string(&ir_path) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(package) = value.get("native_package").and_then(|value| value.as_str()) {
                return package.to_string();
            }
        }
    }
    format!("com.strata.{}", module.replace('-', ""))
}

/// Per-module Android library build file for the Go host: sources
/// are the package's own android tree (shared with the compile
/// gate), dependencies mirror the gate's Lynx + androidx set.
fn module_build_gradle(module: &str, package: &str, lynx: &str) -> String {
    format!(
        "// @generated by strata-cli. Do not edit.\n\
         plugins {{\n    id(\"com.android.library\")\n}}\n\n\
         android {{\n    namespace = \"{package}\"\n    compileSdk = 37\n\n    defaultConfig {{\n        minSdk = 24\n    }}\n\n    sourceSets {{\n        getByName(\"main\") {{\n            val moduleSources = \"$rootDir/../../../packages/modules/{module}/android/src/main/java\"\n            java.srcDirs(moduleSources)\n            kotlin.srcDirs(moduleSources)\n        }}\n    }}\n\n    compileOptions {{\n        sourceCompatibility = JavaVersion.VERSION_21\n        targetCompatibility = JavaVersion.VERSION_21\n    }}\n}}\n\n\
         dependencies {{\n    implementation(\"org.lynxsdk.lynx:lynx:{lynx}\")\n    implementation(\"androidx.annotation:annotation:1.11.0\")\n    implementation(\"androidx.core:core:1.19.1\")\n    implementation(\"androidx.appcompat:appcompat:1.8.0\")\n    implementation(\"com.facebook.device.yearclass:yearclass:2.1.0\")\n}}\n"
    )
}

/// Scan each module's Android Java/Kotlin sources for
/// `@LynxNativeModule(name = "X")` declarations and resolve the
/// fully-qualified twin class (package line + following class or
/// object declaration). Returns (js_name, fqn) in module order;
/// errors when a module has no annotated twin.
fn scan_android_registry(root: &Path, modules: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut registry = Vec::new();
    for module in modules {
        let src_root = root
            .join("packages/modules")
            .join(module)
            .join("android/src/main/java");
        let mut files: Vec<PathBuf> = Vec::new();
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.filter_map(Result::ok) {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, out);
                    } else if path
                        .extension()
                        .is_some_and(|ext| ext == "java" || ext == "kt")
                    {
                        out.push(path);
                    }
                }
            }
        }
        walk(&src_root, &mut files);
        files.sort();
        let mut found: Option<(String, String)> = None;
        for file in &files {
            let Ok(text) = std::fs::read_to_string(file) else {
                continue;
            };
            if file.to_string_lossy().contains("/generated/") {
                continue;
            }
            let Some(annotation_at) = text.find("@LynxNativeModule(") else {
                continue;
            };
            let window = &text[annotation_at..];
            let Some(name) = quoted_in_annotation(window) else {
                continue;
            };
            let Some(class_name) = following_class_name(window) else {
                continue;
            };
            let package = text
                .lines()
                .find_map(|line| line.trim().strip_prefix("package "))
                .map(|line| line.trim().trim_end_matches(';').to_string())
                .ok_or_else(|| format!("{}: missing package declaration", file.display()))?;
            found = Some((name, format!("{package}.{class_name}")));
            break;
        }
        match found {
            Some(entry) => registry.push(entry),
            None => {
                return Err(format!(
                    "module {module}: no @LynxNativeModule twin found under {}",
                    src_root.display()
                ));
            }
        }
    }
    Ok(registry)
}

/// First quoted string inside an annotation invocation, covering
/// Java `@LynxNativeModule(name = "X")` and positional forms.
fn quoted_in_annotation(window: &str) -> Option<String> {
    let start = window.find('"')?;
    let rest = &window[start + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// First `class <Name>` / `object <Name>` declared after the
/// annotation within a bounded window.
fn following_class_name(window: &str) -> Option<String> {
    let scope = &window.chars().take(400).collect::<String>();
    for keyword in ["class ", "object "] {
        let mut search_from = scope.as_str();
        while let Some(at) = search_from.find(keyword) {
            let tail = &search_from[at + keyword.len()..];
            let name: String = tail
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                .collect();
            if !name.is_empty()
                && name
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
            {
                return Some(name);
            }
            search_from = &search_from[at + keyword.len()..];
        }
    }
    None
}

/// Legacy element names for the Class-C views, as registered by
/// the iOS playground host (`LYNX_LAZY_REGISTER_UI` macros) and
/// referenced by the showcase bundle.
fn view_element_name(dir: &str) -> Option<&'static str> {
    Some(match dir {
        "view-linear-gradient" => "linear-gradient",
        "view-blur" => "strata-blur",
        "view-camera" => "strata-camera",
        "view-checkbox" => "strata-checkbox",
        "view-dom" => "strata-dom",
        "view-gl" => "strata-gl",
        "view-glass-effect" => "strata-glass-effect",
        "view-image" => "strata-image",
        "view-mesh-gradient" => "strata-mesh-gradient",
        "view-symbols" => "strata-symbols",
        "view-ui-button" => "strata-ui-button",
        "view-video" => "strata-video",
        "view-widget-card" => "strata-widget-card",
        _ => return None,
    })
}

struct ViewProp {
    js_name: String,
    var_name: String,
    ty: String,
}

struct ViewInfo {
    dir: String,
    element: String,
    class_name: String,
    fqn: String,
    props: Vec<ViewProp>,
}

/// Scan Class-C view templates under `packages/playground/views`:
/// the spec IR supplies prop names/types, the Kotlin template
/// supplies the View class and its backing vars (a var may carry
/// a `Value` suffix the codegen added, e.g. `tintColorValue` for
/// the `tintColor` prop).
fn scan_views(root: &Path) -> Result<Vec<ViewInfo>, String> {
    let views_root = root.join("packages/playground/views");
    let mut dirs: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&views_root) {
        for entry in entries.filter_map(Result::ok) {
            let dir = entry.file_name().to_string_lossy().to_string();
            if view_element_name(&dir).is_some() {
                dirs.push((dir, entry.path()));
            }
        }
    }
    dirs.sort();
    let mut views = Vec::new();
    for (dir, path) in dirs {
        let element = view_element_name(&dir)
            .ok_or_else(|| format!("view {dir}: no element name mapping"))?
            .to_string();
        let ir_text = std::fs::read_to_string(path.join("spec.ir.json"))
            .map_err(|error| format!("{dir}/spec.ir.json: {error}"))?;
        let ir: serde_json::Value =
            serde_json::from_str(&ir_text).map_err(|error| error.to_string())?;
        let ir_props = ir
            .get("view")
            .and_then(|view| view.get("props"))
            .and_then(|props| props.as_array())
            .ok_or_else(|| format!("{dir}: spec.ir.json has no view.props"))?;
        let view_dir = path.join("view");
        let mut kt_files: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&view_dir) {
            for entry in entries.filter_map(Result::ok) {
                let file = entry.path();
                if file.extension().is_some_and(|ext| ext == "kt") {
                    kt_files.push(file);
                }
            }
        }
        kt_files.sort();
        let mut found = None;
        for file in &kt_files {
            let text = std::fs::read_to_string(file)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let Some(class_name) = following_class_name(&text) else {
                continue;
            };
            let package = text
                .lines()
                .find_map(|line| line.trim().strip_prefix("package "))
                .map(|line| line.trim().to_string())
                .ok_or_else(|| format!("{}: missing package", file.display()))?;
            let mut vars: Vec<String> = Vec::new();
            for line in text.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("var ") {
                    if let Some(name) = rest.split(':').next() {
                        vars.push(name.trim().to_string());
                    }
                }
            }
            let mut props = Vec::new();
            for prop in ir_props {
                let js_name = prop
                    .get("name")
                    .and_then(|value| value.as_str())
                    .ok_or_else(|| format!("{dir}: prop without name"))?
                    .to_string();
                let ty = prop
                    .get("ty")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default()
                    .to_string();
                let var_name = if vars.contains(&js_name) {
                    js_name.clone()
                } else if vars.contains(&format!("{js_name}Value")) {
                    format!("{js_name}Value")
                } else {
                    return Err(format!(
                        "{dir}: no template var for prop {js_name} (vars: {vars:?})"
                    ));
                };
                props.push(ViewProp {
                    js_name,
                    var_name,
                    ty,
                });
            }
            found = Some(ViewInfo {
                dir: dir.clone(),
                element,
                class_name: class_name.clone(),
                fqn: format!("{package}.{class_name}"),
                props,
            });
            break;
        }
        match found {
            Some(view) => views.push(view),
            None => return Err(format!("{dir}: no Kotlin view template found")),
        }
    }
    Ok(views)
}

/// Generated Kotlin registering every Class-C element with a
/// `Behavior` + `LynxUI` wrapper around its template View.
fn render_view_behaviors(views: &[ViewInfo]) -> String {
    let out = String::from(
        "// @generated by strata-cli. Do not edit.\npackage com.strata.go\n\nimport android.content.Context\nimport com.lynx.react.bridge.ReadableArray\nimport com.lynx.react.bridge.ReadableMap\nimport com.lynx.tasm.LynxViewBuilder\nimport com.lynx.tasm.behavior.Behavior\nimport com.lynx.tasm.behavior.LynxContext\nimport com.lynx.tasm.behavior.LynxProp\nimport com.lynx.tasm.behavior.ui.LynxUI\n{imports}\n",
    );
    let imports = views
        .iter()
        .map(|view| format!("import {}\n", view.fqn))
        .collect::<String>();
    let mut out = out.replace("{imports}", &imports);
    for view in views {
        let ui_name = format!("{}UI", view.class_name);
        let behavior_name = format!("{}Behavior", view.class_name);
        out.push_str(&format!(
            "class {behavior_name} : Behavior(\"{}\") {{\n    override fun createUI(context: LynxContext): LynxUI<*> = {ui_name}(context)\n}}\n\n",
            view.element
        ));
        out.push_str(&format!(
            "class {ui_name}(context: LynxContext) : LynxUI<{}>(context) {{\n    override fun createView(context: Context): {} = {}(context)\n",
            view.class_name, view.class_name, view.class_name
        ));
        for prop in &view.props {
            let setter = match prop.ty.as_str() {
                "string" => format!(
                    "    @LynxProp(name = \"{}\")\n    fun setProp{}(value: String) {{ view.{} = value }}\n",
                    prop.js_name,
                    cap_name(&prop.js_name),
                    prop.var_name
                ),
                "boolean" => format!(
                    "    @LynxProp(name = \"{}\")\n    fun setProp{}(value: Boolean) {{ view.{} = value }}\n",
                    prop.js_name,
                    cap_name(&prop.js_name),
                    prop.var_name
                ),
                "number" => format!(
                    "    @LynxProp(name = \"{}\")\n    fun setProp{}(value: Double) {{ view.{} = value }}\n",
                    prop.js_name,
                    cap_name(&prop.js_name),
                    prop.var_name
                ),
                "string[]" => format!(
                    "    @LynxProp(name = \"{}\")\n    fun setProp{}(value: ReadableArray) {{ view.{} = (0 until value.size()).map {{ value.getString(it) ?: \"\" }} }}\n",
                    prop.js_name,
                    cap_name(&prop.js_name),
                    prop.var_name
                ),
                "number[]" => format!(
                    "    @LynxProp(name = \"{}\")\n    fun setProp{}(value: ReadableArray) {{ view.{} = (0 until value.size()).map {{ value.getDouble(it) }} }}\n",
                    prop.js_name,
                    cap_name(&prop.js_name),
                    prop.var_name
                ),
                _ => format!(
                    "    @LynxProp(name = \"{}\")\n    fun setProp{}(value: ReadableMap) {{ view.{} = value.toString() }}\n",
                    prop.js_name,
                    cap_name(&prop.js_name),
                    prop.var_name
                ),
            };
            out.push_str(&setter);
        }
        out.push_str("}\n\n");
    }
    out.push_str("object StrataViewBehaviors {\n    fun registerAll(builder: LynxViewBuilder) {\n");
    for view in views {
        out.push_str(&format!(
            "        builder.addBehavior({}Behavior())\n",
            view.class_name
        ));
    }
    out.push_str("    }\n}\n");
    out
}

fn cap_name(js_name: &str) -> String {
    let mut chars = js_name.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

/// Compute the Strata Go shell baseline (M7): engine pins from
/// `audit/PINS.json`, module/view inventory from spec IRs, and merged
/// plist/manifest via the prebuild permission pipeline. Existing
/// files under `out_dir` seed the idempotent merges.
fn go_plan(
    root: &Path,
    config: &strata_prebuild::Config,
    out_dir: &Path,
) -> Result<Vec<(PathBuf, String)>, String> {
    let pins_text = std::fs::read_to_string(root.join("audit/PINS.json"))
        .map_err(|error| format!("audit/PINS.json: {error}"))?;
    let pins: serde_json::Value =
        serde_json::from_str(&pins_text).map_err(|error| error.to_string())?;
    let lynx = pins
        .get("engine")
        .and_then(|engine| engine.get("lynx"))
        .and_then(|value| value.as_str())
        .ok_or_else(|| "audit/PINS.json: engine.lynx missing".to_string())?
        .to_string();
    let nitro = pins
        .get("nitro")
        .and_then(|nitro| nitro.get("react-native-nitro-modules"))
        .and_then(|value| value.as_str())
        .ok_or_else(|| "audit/PINS.json: nitro.react-native-nitro-modules missing".to_string())?
        .to_string();

    let ir_paths = strata_prebuild::discover_ir(root);
    let (modules, annotated) =
        strata_prebuild::collect_permissions(&ir_paths).map_err(|error| error.to_string())?;
    let frozen = strata_prebuild::load_frozen(root).map_err(|error| error.to_string())?;
    let resolved = strata_prebuild::resolve_permissions(&annotated, &frozen)
        .map_err(|error| error.to_string())?;

    let mut views: Vec<String> = Vec::new();
    let views_root = root.join("packages/playground/views");
    if let Ok(entries) = std::fs::read_dir(&views_root) {
        for entry in entries.filter_map(Result::ok) {
            let ir = entry.path().join("spec.ir.json");
            if ir.is_file() {
                let text = std::fs::read_to_string(&ir)
                    .map_err(|error| format!("{}: {error}", ir.display()))?;
                let value: serde_json::Value =
                    serde_json::from_str(&text).map_err(|error| error.to_string())?;
                if let Some(module) = value.get("module").and_then(|value| value.as_str()) {
                    views.push(module.to_string());
                }
            }
        }
    }
    views.sort();

    let manifest = serde_json::json!({
        "version": 1,
        "engines": { "lynx": lynx, "nitro": nitro },
        "modules": modules,
        "views": views,
    });
    let mut outputs: Vec<(PathBuf, String)> = vec![(
        PathBuf::from("go.manifest.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&manifest).map_err(|error| error.to_string())?
        ),
    )];

    if config.ios {
        let plist_path = out_dir.join("ios/Info.plist");
        let existing = std::fs::read_to_string(&plist_path).ok();
        let scaffold = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>CFBundleDisplayName</key>\n\t<string>Strata Go</string>\n\t<key>CFBundleName</key>\n\t<string>StrataGo</string>\n</dict>\n</plist>\n";
        let merged =
            strata_prebuild::merge_plist(existing.as_deref().or(Some(scaffold)), &resolved.ios)
                .map_err(|error| error.to_string())?;
        outputs.push((PathBuf::from("ios/Info.plist"), merged));
        outputs.push((
            PathBuf::from("ios/Package.swift"),
            strata_prebuild::render_spm(&modules),
        ));
    }
    if config.android {
        // App-module manifest (package + label scaffold), merged with
        // the frozen permission set. The prebuild baseline keeps its
        // fragment at android/AndroidManifest.xml; the Go app consumes
        // the merged app manifest under app/src/main/.
        let manifest_path = out_dir.join("android/app/src/main/AndroidManifest.xml");
        let existing = std::fs::read_to_string(&manifest_path).ok();
        let scaffold = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.strata.go\">\n    <uses-permission android:name=\"android.permission.INTERNET\" />\n    <application android:name=\".StrataGoApplication\" android:label=\"Strata Go\" android:usesCleartextTraffic=\"true\">\n        <activity android:name=\".MainActivity\" android:exported=\"true\">\n            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\" />\n                <category android:name=\"android.intent.category.LAUNCHER\" />\n            </intent-filter>\n        </activity>\n    </application>\n</manifest>\n";
        let merged = strata_prebuild::merge_manifest(
            existing.as_deref().or(Some(scaffold)),
            &resolved.android,
        )
        .map_err(|error| error.to_string())?;
        outputs.push((
            PathBuf::from("android/app/src/main/AndroidManifest.xml"),
            merged,
        ));
        let mut settings = strata_prebuild::render_gradle_settings(&modules);
        settings.push_str("include(\":app\")\n");
        // Full host wiring: every module becomes a library project
        // whose sourceSets point at the package's android tree, the
        // app depends on all of them, and a generated registry
        // registers each @LynxNativeModule class with the
        // LynxViewBuilder at startup.
        let registry = scan_android_registry(root, &modules)?;
        let view_templates = scan_views(root)?;
        let mut view_src_dirs = String::new();
        for view in &view_templates {
            view_src_dirs.push_str(&format!(
                "            kotlin.srcDirs(\"$rootDir/../../../packages/playground/views/{}/view\")\n",
                view.dir
            ));
            view_src_dirs.push_str(&format!(
                "            java.srcDirs(\"$rootDir/../../../packages/playground/views/{}/view\")\n",
                view.dir
            ));
        }
        for module in &modules {
            let package = android_native_package(root, module);
            outputs.push((
                PathBuf::from(format!("android/modules/{module}/build.gradle.kts")),
                module_build_gradle(module, &package, &lynx),
            ));
        }
        outputs.push((PathBuf::from("android/settings.gradle.kts"), settings));
        outputs.push((
            PathBuf::from("android/build.gradle.kts"),
            "// @generated by strata-cli. Do not edit.\nplugins {\n    id(\"com.android.application\") version \"9.5.3\" apply false\n    id(\"com.android.library\") version \"9.5.3\" apply false\n}\n".to_string(),
        ));
        let mut app_deps = String::from(
            "    implementation(\"org.lynxsdk.lynx:lynx:LYNX_VERSION\")\n    implementation(\"androidx.core:core:1.19.1\")\n    implementation(\"androidx.appcompat:appcompat:1.8.0\")\n",
        );
        app_deps = app_deps.replace("LYNX_VERSION", &lynx);
        for module in &modules {
            app_deps.push_str(&format!(
                "    implementation(project(\":modules:{module}\"))\n"
            ));
        }
        outputs.push((
            PathBuf::from("android/app/src/main/java/com/strata/go/StrataViewBehaviors.kt"),
            render_view_behaviors(&view_templates),
        ));
        outputs.push((
            PathBuf::from("android/app/build.gradle.kts"),
            format!(
                "// @generated by strata-cli. Do not edit.\nplugins {{\n    id(\"com.android.application\")\n}}\n\nandroid {{\n    namespace = \"com.strata.go\"\n    compileSdk = 37\n\n    defaultConfig {{\n        applicationId = \"com.strata.go\"\n        minSdk = 24\n        targetSdk = 37\n        versionCode = 1\n        versionName = \"0.1.0\"\n    }}\n\n    sourceSets {{\n        getByName(\"main\") {{\n{view_src_dirs}        }}\n    }}\n}}\n\ndependencies {{\n{app_deps}}}\n"
            ),
        ));
        outputs.push((
            PathBuf::from("android/app/src/main/java/com/strata/go/MainActivity.kt"),
            "// @generated by strata-cli. Do not edit.\npackage com.strata.go\n\nimport android.app.Activity\nimport android.os.Bundle\nimport android.util.Log\nimport com.lynx.tasm.LynxLoadMeta\nimport com.lynx.tasm.LynxView\nimport com.lynx.tasm.LynxViewBuilder\n\n/**\n * Strata Go dual-engine host entry. Registers every generated\n * module twin with the LynxViewBuilder, then loads the Lynx\n * bundle from the dev server (lynx_url intent extra overrides\n * the default emulator loopback URL).\n */\nclass MainActivity : Activity() {\n    override fun onCreate(savedInstanceState: Bundle?) {\n        super.onCreate(savedInstanceState)\n        val url = intent?.getStringExtra(\"lynx_url\") ?: DEFAULT_URL\n        Log.d(\"StrataGo\", \"onCreate url=$url\")\n        val builder = LynxViewBuilder(this)\n        StrataModuleRegistry.registerAll(builder)\n        StrataViewBehaviors.registerAll(builder)\n        Log.d(\"StrataGo\", \"registered\")\n        val lynxView = LynxView(this, builder)\n        Log.d(\"StrataGo\", \"view created\")\n        val meta = LynxLoadMeta.Builder().apply { setUrl(url) }.build()\n        lynxView.loadTemplate(meta)\n        Log.d(\"StrataGo\", \"loadTemplate called\")\n        setContentView(lynxView)\n    }\n\n    companion object {\n        const val DEFAULT_URL = \"http://10.0.2.2:8787/bundles/hostshowcase.lynx.bundle?fullscreen=true&enable_napi_addon=true\"\n    }\n}\n".to_string(),
        ));
        outputs.push((
            PathBuf::from("android/app/src/main/java/com/strata/go/StrataGoApplication.kt"),
            "// @generated by strata-cli. Do not edit.\npackage com.strata.go\n\nimport android.app.Application\nimport com.lynx.tasm.INativeLibraryLoader\nimport com.lynx.tasm.LynxEnv\nimport com.lynx.tasm.behavior.BuiltInBehavior\nimport com.lynx.tasm.provider.AbsTemplateProvider\nimport java.net.HttpURLConnection\nimport java.net.URL\n\n/** HTTP template provider: fetches bundle bytes off-thread. */\nclass HttpTemplateProvider : AbsTemplateProvider() {\n    override fun loadTemplate(url: String, callback: Callback) {\n        android.util.Log.d(\"StrataGo\", \"provider loadTemplate: $url\")\n        Thread {\n            try {\n                val connection = URL(url).openConnection() as HttpURLConnection\n                connection.connectTimeout = 10_000\n                connection.readTimeout = 30_000\n                val bytes = connection.inputStream.use { it.readBytes() }\n                android.util.Log.d(\"StrataGo\", \"fetched ${bytes.size} bytes\")\n                callback.onSuccess(bytes)\n            } catch (e: Exception) {\n                android.util.Log.e(\"StrataGo\", \"fetch failed\", e)\n                callback.onFailed(e.message ?: \"template fetch failed\")\n            }\n        }.start()\n    }\n}\n\n/**\n * Prepares the Lynx engine (native libraries + template\n * provider) before the host activity loads any template.\n */\nclass StrataGoApplication : Application() {\n    override fun onCreate() {\n        super.onCreate()\n        val loader =\n            object : INativeLibraryLoader {\n                override fun loadLibrary(name: String) {\n                    System.loadLibrary(name)\n                }\n            }\n        LynxEnv.inst().init(this, loader, HttpTemplateProvider(), BuiltInBehavior())\n    }\n}\n".to_string(),
        ));
        let mut registry_body = String::new();
        for (js_name, fqn) in &registry {
            registry_body.push_str(&format!(
                "        builder.registerModule(\"{js_name}\", {fqn}::class.java)\n"
            ));
        }
        outputs.push((
            PathBuf::from("android/app/src/main/java/com/strata/go/StrataModuleRegistry.kt"),
            format!(
                "// @generated by strata-cli. Do not edit.\npackage com.strata.go\n\nimport com.lynx.tasm.LynxViewBuilder\n\n/**\n * Generated from the @LynxNativeModule annotations in each\n * module's Android sources; keep in sync via `strata go`.\n */\nobject StrataModuleRegistry {{\n    fun registerAll(builder: LynxViewBuilder) {{\n{registry_body}    }}\n}}\n"
            ),
        ));
    }
    if config.ios {
        outputs.push((
            PathBuf::from("ios/Sources/StrataModules/StrataModules.swift"),
            "// @generated by strata-cli. Do not edit.\n\n/// Namespace anchor for the generated module targets (M7 seed).\n/// Per-module Swift products land with native integration.\npublic enum StrataModules {}\n".to_string(),
        ));
        let module_literals = modules
            .iter()
            .map(|module| format!("\"{module}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let view_literals = views
            .iter()
            .map(|view| format!("\"{view}\""))
            .collect::<Vec<_>>()
            .join(", ");
        outputs.push((
            PathBuf::from("ios/Sources/StrataGo/StrataGoManifest.swift"),
            format!(
                "// @generated by strata-cli. Do not edit.\nimport Foundation\n\n/// Engine pins + module/view inventory for the Strata Go shell.\npublic enum StrataGoManifest {{\n  public static let lynxEngineVersion = \"{lynx}\"\n  public static let nitroVersion = \"{nitro}\"\n  public static let modules: [String] = [{module_literals}]\n  public static let views: [String] = [{view_literals}]\n}}\n"
            ),
        ));
        // Full iOS host: the playground StrataHost app (Podfile,
        // xcodeproj, app sources incl. the 13 lazy-registered UI
        // components) transformed StrataHost -> StrataGo. Template
        // absence (unit fixtures) skips emission.
        let host_root = root.join("packages/playground/src/host");
        let host_app = host_root.join("StrataHost");
        if host_root.join("Podfile").is_file() {
            let transform = |text: &str| -> String {
                text.replace("org.strata.host", "com.strata.go")
                    .replace("StrataHost", "\u{1}Host")
                    .replace("Strata", "StrataGo")
                    .replace("\u{1}Host", "StrataGo")
                    .replace("The StrataGo Authors", "The Strata Authors")
            };
            let read_transformed = |path: &Path| -> Result<String, String> {
                let text = std::fs::read_to_string(path)
                    .map_err(|error| format!("{}: {error}", path.display()))?;
                Ok(transform(&text))
            };
            outputs.push((
                PathBuf::from("ios/Podfile"),
                read_transformed(&host_root.join("Podfile"))?,
            ));
            outputs.push((
                PathBuf::from("ios/StrataGo.xcodeproj/project.pbxproj"),
                read_transformed(&host_root.join("StrataHost.xcodeproj/project.pbxproj"))?,
            ));
            outputs.push((
                PathBuf::from("ios/StrataGo.xcworkspace/contents.xcworkspacedata"),
                read_transformed(
                    &host_root.join("StrataHost.xcworkspace/contents.xcworkspacedata"),
                )?,
            ));
            let mut app_files: Vec<PathBuf> = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&host_app) {
                for entry in entries.filter_map(Result::ok) {
                    let file = entry.path();
                    let ext_ok = file
                        .extension()
                        .is_some_and(|ext| ext == "h" || ext == "m" || ext == "plist");
                    let name_ok = file
                        .file_name()
                        .is_some_and(|name| name == "Host.entitlements");
                    if file.is_file() && (ext_ok || name_ok) {
                        app_files.push(file);
                    }
                }
            }
            app_files.sort();
            for file in app_files {
                let renamed = file
                    .file_name()
                    .map(|name| name.to_string_lossy().replace("Strata", "StrataGo"))
                    .unwrap_or_default();
                outputs.push((
                    PathBuf::from(format!("ios/StrataGo/{renamed}")),
                    read_transformed(&file)?,
                ));
            }
            outputs.push((
                PathBuf::from("ios/.gitignore"),
                "Pods/\nbuild/\nxcuserdata/\n*.xcuserdatad/\n*.moved-aside\n*.hmap\n".to_string(),
            ));
            let deps = modules
                .iter()
                .map(|module| format!("    \"@strata/{module}\": \"workspace:*\""))
                .collect::<Vec<_>>()
                .join(",\n");
            outputs.push((
                PathBuf::from("package.json"),
                format!(
                    "{{\n  \"name\": \"@strata/go\",\n  \"version\": \"0.1.0\",\n  \"private\": true,\n  \"description\": \"Strata Go dual-engine host app\",\n  \"dependencies\": {{\n{deps}\n  }}\n}}\n"
                ),
            ));
        }
    }
    Ok(outputs)
}

fn go_drifted(root: &Path, config: &strata_prebuild::Config, out_dir: &Path) -> Vec<String> {
    match go_plan(root, config, out_dir) {
        Ok(planned) => planned
            .iter()
            .filter(|(relative, content)| {
                std::fs::read_to_string(out_dir.join(relative))
                    .ok()
                    .as_deref()
                    != Some(content.as_str())
            })
            .map(|(relative, _)| relative.display().to_string())
            .collect(),
        Err(_) => vec!["<go plan failed>".to_string()],
    }
}

fn cmd_go(root: &Path, options: &Options) -> Result<String, String> {
    let out_dir = options.out.clone().unwrap_or_else(|| root.join("apps/go"));
    let config_path = options
        .config
        .clone()
        .unwrap_or_else(|| root.join("strata.config.json"));
    let config = strata_prebuild::Config::load(&config_path).map_err(|error| error.to_string())?;

    if options.check {
        let drifted = go_drifted(root, &config, &out_dir);
        if drifted.is_empty() {
            Ok("strata go: check clean".to_string())
        } else {
            Err(format!("strata go: drifted: {}", drifted.join(", ")))
        }
    } else {
        let planned = go_plan(root, &config, &out_dir)?;
        for (relative, content) in &planned {
            let path = out_dir.join(relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| format!("{}: {error}", parent.display()))?;
            }
            std::fs::write(&path, content)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
        // Binary iOS host assets the text plan cannot carry: the
        // showcase bundle, the sample video, and the asset catalog
        // copied verbatim from the playground host. Missing sources
        // (fresh clone before `pnpm build`) are skipped; the host
        // build then fails loudly on the missing resource.
        if config.ios {
            let bundle_src = root.join("packages/playground/dist/hostshowcase.lynx.bundle");
            if bundle_src.is_file() {
                std::fs::copy(&bundle_src, out_dir.join("ios/StrataGo/host.lynx.bundle"))
                    .map_err(|error| format!("host.lynx.bundle copy: {error}"))?;
            }
            let host_app = root.join("packages/playground/src/host/StrataHost");
            let sample_src = host_app.join("sample.mp4");
            if sample_src.is_file() {
                std::fs::copy(&sample_src, out_dir.join("ios/StrataGo/sample.mp4"))
                    .map_err(|error| format!("sample.mp4 copy: {error}"))?;
            }
            fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
                std::fs::create_dir_all(dst)
                    .map_err(|error| format!("{}: {error}", dst.display()))?;
                if let Ok(entries) = std::fs::read_dir(src) {
                    for entry in entries.filter_map(Result::ok) {
                        let from = entry.path();
                        let to = dst.join(entry.file_name());
                        if from.is_dir() {
                            copy_dir(&from, &to)?;
                        } else {
                            std::fs::copy(&from, &to)
                                .map_err(|error| format!("{}: {error}", to.display()))?;
                        }
                    }
                }
                Ok(())
            }
            let assets_src = host_app.join("Assets.xcassets");
            if assets_src.is_dir() {
                copy_dir(&assets_src, &out_dir.join("ios/StrataGo/Assets.xcassets"))?;
            }
        }
        Ok(format!(
            "strata go: wrote {} file(s) to {}",
            planned.len(),
            out_dir.display()
        ))
    }
}

fn cmd_doctor(root: &Path) -> Result<String, String> {
    let mut checks = pin_checks(root);
    let options = Options::default();

    let (config_path, prebuild_out) = prebuild_paths(root, &options);
    let prebuild_ok = strata_prebuild::Config::load(&config_path)
        .ok()
        .and_then(|config| strata_prebuild::check(root, &config, &prebuild_out).ok())
        .is_some_and(|drifted| drifted.is_empty());
    checks.push((
        "prebuild:baseline".to_string(),
        prebuild_ok,
        "apps/prebuild matches specs + frozen permission data".to_string(),
    ));

    let (app_dir, routes_out) = routes_paths(root, &options);
    let routes_ok = strata_router::check(&app_dir, &routes_out)
        .map(|drifted| drifted.is_empty())
        .unwrap_or(false);
    checks.push((
        "routes:baseline".to_string(),
        routes_ok,
        "apps/router-example artifacts match the app/ tree".to_string(),
    ));

    let go_out = root.join("apps/go");
    let go_ok = strata_prebuild::Config::load(&config_path)
        .map(|config| go_drifted(root, &config, &go_out).is_empty())
        .unwrap_or(false);
    checks.push((
        "go:baseline".to_string(),
        go_ok,
        "apps/go shell baseline matches specs + frozen permission data".to_string(),
    ));

    let mut failed = 0_usize;
    for (name, ok, detail) in &checks {
        println!(
            "[{}] {} — {}",
            if *ok { "PASS" } else { "FAIL" },
            name,
            detail
        );
        if !ok {
            failed += 1;
        }
    }
    if failed > 0 {
        return Err(format!("strata doctor: {failed} check(s) failed"));
    }
    Ok(format!("strata doctor: all {} checks green", checks.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, content).unwrap();
    }

    #[test]
    fn pin_checks_read_fixture_root() {
        let root = std::env::temp_dir().join(format!("strata-cli-pins-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(&root, "audit/PINS.json", r#"{"engine": {"lynx": "4.3.0"}}"#);
        write(
            &root,
            "packages/playground/package.json",
            r#"{"devDependencies": {"typescript": "^6.0.3"}}"#,
        );
        write(
            &root,
            "packages/modules/sqlite/package.json",
            r#"{"devDependencies": {"react-native-nitro-modules": "0.37.2"}}"#,
        );
        let checks = pin_checks(&root);
        assert_eq!(checks.len(), 3);
        assert!(checks.iter().all(|(_, ok, _)| *ok));

        write(&root, "audit/PINS.json", r#"{"engine": {"lynx": "4.2.0"}}"#);
        let checks = pin_checks(&root);
        assert!(!checks[0].1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn go_plan_renders_shell_baseline() {
        let root = std::env::temp_dir().join(format!("strata-cli-go-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root,
            "audit/PINS.json",
            r#"{"engine": {"lynx": "4.3.0"}, "nitro": {"react-native-nitro-modules": "0.37.2"}}"#,
        );
        write(
            &root,
            "docs/permissions/perms.json",
            r#"{"permissions": [{"name": "CAMERA", "constantValue": "android.permission.CAMERA"}]}"#,
        );
        write(
            &root,
            "docs/permissions/perms-unified-id-map.md",
            "| **camera_access** | `android.permission.CAMERA` | `NSCameraUsageDescription` | Grants access to the device camera. |\n",
        );
        write(&root, "docs/permissions/raw-perms-ios-doc.md", "");
        write(
            &root,
            "packages/modules/camera/spec.ir.json",
            r#"{"module": "camera", "methods": [{"permissions": ["android:android.permission.CAMERA", "ios:NSCameraUsageDescription"]}]}"#,
        );
        write(
            &root,
            "packages/modules/camera/android/src/main/java/com/strata/camera/CameraModule.java",
            "package com.strata.camera;\n\n@LynxNativeModule(name = \"CameraModule\")\npublic class CameraModule {}\n",
        );
        write(
            &root,
            "packages/playground/src/host/Podfile",
            "project './StrataHost.xcodeproj'\n  target 'StrataHost' do\n",
        );
        write(
            &root,
            "packages/playground/src/host/StrataHost.xcodeproj/project.pbxproj",
            "StrataHost org.strata.host StrataGL.m\n",
        );
        write(
            &root,
            "packages/playground/src/host/StrataHost.xcworkspace/contents.xcworkspacedata",
            "group:StrataHost.xcodeproj\n",
        );
        write(
            &root,
            "packages/playground/src/host/StrataHost/main.m",
            "#import \"StrataGL.h\"\n// org.strata.host\n",
        );
        write(
            &root,
            "packages/playground/views/view-blur/spec.ir.json",
            r#"{"module": "view-blur", "methods": [], "view": {"element": "StrataBlurView", "props": [{"name": "intensity", "ty": "number"}]}}"#,
        );
        write(
            &root,
            "packages/playground/views/view-blur/view/StrataBlurView.kt",
            "package com.strata.viewblur\n\nclass StrataBlurView(context: Context) : View(context) {\n  var intensity: Double = 0.0\n}\n",
        );

        let config = strata_prebuild::Config {
            ios: true,
            android: true,
        };
        let planned = go_plan(&root, &config, &root.join("apps/go")).unwrap();
        let names: Vec<String> = planned
            .iter()
            .map(|(path, _)| path.display().to_string())
            .collect();
        assert_eq!(names.len(), 20);
        for expected in [
            "go.manifest.json",
            "ios/Info.plist",
            "ios/Package.swift",
            "android/app/src/main/AndroidManifest.xml",
            "android/settings.gradle.kts",
            "android/build.gradle.kts",
            "android/app/build.gradle.kts",
            "android/app/src/main/java/com/strata/go/MainActivity.kt",
            "ios/Sources/StrataModules/StrataModules.swift",
            "ios/Sources/StrataGo/StrataGoManifest.swift",
            "ios/Podfile",
            "ios/StrataGo.xcodeproj/project.pbxproj",
            "ios/StrataGo.xcworkspace/contents.xcworkspacedata",
            "ios/StrataGo/main.m",
            "ios/.gitignore",
            "package.json",
            "android/modules/camera/build.gradle.kts",
            "android/app/src/main/java/com/strata/go/StrataModuleRegistry.kt",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}"
            );
        }
        let manifest = &planned[0].1;
        assert!(manifest.contains("\"lynx\": \"4.3.0\""));
        assert!(manifest.contains("\"camera\""));
        assert!(manifest.contains("\"view-blur\""));
        let plist = &planned[1].1;
        assert!(plist.contains("CFBundleName"));
        assert!(plist.contains("NSCameraUsageDescription"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
