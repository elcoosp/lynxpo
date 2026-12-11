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
                    version.starts_with("4.2."),
                    format!("engine.lynx={version} (minor-aligned 4.2.x)"),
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
        let scaffold = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"com.strata.go\">\n    <application android:label=\"Strata Go\" />\n</manifest>\n";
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
        // Gradle requires included project directories to exist; each
        // module gets an empty scaffold dir (build files land with
        // native integration).
        for module in &modules {
            outputs.push((
                PathBuf::from(format!("android/modules/{module}/.gitkeep")),
                String::new(),
            ));
        }
        outputs.push((PathBuf::from("android/settings.gradle.kts"), settings));
        outputs.push((
            PathBuf::from("android/build.gradle.kts"),
            "// @generated by strata-cli. Do not edit.\nplugins {\n    id(\"com.android.application\") version \"9.5.0\" apply false\n}\n".to_string(),
        ));
        outputs.push((
            PathBuf::from("android/app/build.gradle.kts"),
            "// @generated by strata-cli. Do not edit.\nplugins {\n    id(\"com.android.application\")\n}\n\nandroid {\n    namespace = \"com.strata.go\"\n    compileSdk = 37\n\n    defaultConfig {\n        applicationId = \"com.strata.go\"\n        minSdk = 24\n        targetSdk = 37\n        versionCode = 1\n        versionName = \"0.1.0\"\n    }\n}\n\ndependencies {}\n".to_string(),
        ));
        outputs.push((
            PathBuf::from("android/app/src/main/java/com/strata/go/MainActivity.kt"),
            "// @generated by strata-cli. Do not edit.\npackage com.strata.go\n\nimport android.app.Activity\nimport android.os.Bundle\nimport android.widget.TextView\n\n/**\n * Strata Go dual-engine shell entry (M7 seed). Engine selection,\n * bundle loading (Lynx URL flow / Nitro host), and module\n * registration land with native integration; this generated stub\n * keeps the app module compilable.\n */\nclass MainActivity : Activity() {\n    override fun onCreate(savedInstanceState: Bundle?) {\n        super.onCreate(savedInstanceState)\n        val label = TextView(this)\n        label.text = \"Strata Go (shell skeleton — see apps/go/README.md)\"\n        setContentView(label)\n    }\n}\n".to_string(),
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
        write(&root, "audit/PINS.json", r#"{"engine": {"lynx": "4.2.0"}}"#);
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

        write(&root, "audit/PINS.json", r#"{"engine": {"lynx": "4.3.0"}}"#);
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
            r#"{"engine": {"lynx": "4.2.0"}, "nitro": {"react-native-nitro-modules": "0.37.2"}}"#,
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
            "packages/playground/views/view-blur/spec.ir.json",
            r#"{"module": "view-blur", "methods": []}"#,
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
        assert_eq!(names.len(), 11);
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
            "android/modules/camera/.gitkeep",
        ] {
            assert!(
                names.iter().any(|name| name == expected),
                "missing {expected}"
            );
        }
        let manifest = &planned[0].1;
        assert!(manifest.contains("\"lynx\": \"4.2.0\""));
        assert!(manifest.contains("\"camera\""));
        assert!(manifest.contains("\"view-blur\""));
        let plist = &planned[1].1;
        assert!(plist.contains("CFBundleName"));
        assert!(plist.contains("NSCameraUsageDescription"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
