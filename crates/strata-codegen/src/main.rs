//! CLI for `strata-codegen`.
//!
//! ```text
//! strata-codegen <spec.ts> --out <dir>
//! strata-codegen generate <spec.ts> --out <dir> [--check]
//! strata-codegen generate --all [--root <repo>] [--out <dir>] [--check]
//! strata-codegen doctor [--root <repo>]
//! ```

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use strata_codegen::{Emitted, compile, emit};

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return ExitCode::from(2);
    }
    match args.remove(0).as_str() {
        "generate" | "gen" => generate(args),
        "doctor" => doctor(args),
        "--help" | "-h" | "help" => {
            usage();
            ExitCode::SUCCESS
        }
        first => legacy(first, args),
    }
}

fn usage() {
    eprintln!(
        "usage:\n  strata-codegen <spec.ts> --out <dir>\n  \
         strata-codegen generate <spec.ts> --out <dir> [--check]\n  \
         strata-codegen generate --all [--root <repo>] [--out <dir>] [--check]\n  \
         strata-codegen doctor [--root <repo>]"
    );
}

struct Options {
    spec: Option<PathBuf>,
    out: Option<PathBuf>,
    root: PathBuf,
    all: bool,
    check: bool,
}

fn parse_options(args: Vec<String>) -> Result<Options, String> {
    let mut options = Options {
        spec: None,
        out: None,
        root: PathBuf::from("."),
        all: false,
        check: false,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" | "-o" => {
                options.out = Some(PathBuf::from(
                    args.next().ok_or("--out requires a directory")?,
                ));
            }
            "--root" => {
                options.root = PathBuf::from(args.next().ok_or("--root requires a path")?);
            }
            "--all" => options.all = true,
            "--check" => options.check = true,
            "--help" | "-h" => return Err("help".to_string()),
            other if other.starts_with('-') => return Err(format!("unknown option `{other}`")),
            other if options.spec.is_none() => options.spec = Some(PathBuf::from(other)),
            other => return Err(format!("unexpected argument `{other}`")),
        }
    }
    Ok(options)
}

fn legacy(first: &str, rest: Vec<String>) -> ExitCode {
    let mut args = vec![first.to_string()];
    args.extend(rest);
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("strata-codegen: {error}");
            usage();
            return ExitCode::from(2);
        }
    };
    let (Some(spec), Some(out)) = (options.spec, options.out) else {
        usage();
        return ExitCode::from(2);
    };
    compile_one(&spec, &out)
}

fn generate(args: Vec<String>) -> ExitCode {
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) if error == "help" => {
            usage();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("strata-codegen: {error}");
            usage();
            return ExitCode::from(2);
        }
    };

    let out = options
        .out
        .unwrap_or_else(|| options.root.join(".strata/generated"));
    if options.all {
        return generate_all(&options.root, &out, options.check);
    }
    let Some(spec) = options.spec else {
        eprintln!("strata-codegen: generate needs a spec path or --all");
        return ExitCode::from(2);
    };
    if options.check {
        check_one(&spec, &out)
    } else {
        compile_one(&spec, &out)
    }
}

fn compile_one(spec_path: &Path, out_dir: &Path) -> ExitCode {
    let (spec, source) = match read_spec(spec_path) {
        Ok(value) => value,
        Err(code) => return code,
    };
    let emitted = emit(&spec);
    if let Err(error) = write_emitted(&emitted, out_dir) {
        eprintln!("strata-codegen: {error}");
        return ExitCode::FAILURE;
    }
    println!(
        "strata-codegen: compiled {} ({} methods) -> {} files in {}",
        spec.module,
        spec.methods.len(),
        emitted.files.len(),
        out_dir.display()
    );
    let _ = source;
    ExitCode::SUCCESS
}

fn check_one(spec_path: &Path, out_dir: &Path) -> ExitCode {
    let (spec, _) = match read_spec(spec_path) {
        Ok(value) => value,
        Err(code) => return code,
    };
    let emitted = emit(&spec);
    let issues = compare_emitted(&emitted, out_dir);
    if issues.is_empty() {
        println!(
            "strata-codegen: {} up to date ({} files)",
            spec.module,
            emitted.files.len()
        );
        ExitCode::SUCCESS
    } else {
        for issue in issues {
            eprintln!("strata-codegen: {issue}");
        }
        ExitCode::FAILURE
    }
}

fn generate_all(root: &Path, out_dir: &Path, check: bool) -> ExitCode {
    let specs = match discover_specs(root) {
        Ok(specs) => specs,
        Err(error) => {
            eprintln!("strata-codegen: {error}");
            return ExitCode::FAILURE;
        }
    };
    if specs.is_empty() {
        eprintln!("strata-codegen: no specs found under {}", root.display());
        return ExitCode::FAILURE;
    }

    let mut failures = 0_usize;
    for spec_path in &specs {
        let (spec, _) = match read_spec(spec_path) {
            Ok(value) => value,
            Err(_) => {
                failures += 1;
                continue;
            }
        };
        let emitted = emit(&spec);
        let module_out = out_dir.join(&spec.module);
        if check {
            let mut issues = compare_emitted(&emitted, &module_out);
            let second = emit(&spec);
            if !same_emitted(&emitted, &second) {
                issues.push(format!("{}: emitter is not idempotent", spec.module));
            }
            if issues.is_empty() {
                println!(
                    "strata-codegen: {} up to date ({} files)",
                    spec.module,
                    emitted.files.len()
                );
            } else {
                failures += 1;
                for issue in issues {
                    eprintln!("strata-codegen: {issue}");
                }
            }
        } else if let Err(error) = write_emitted(&emitted, &module_out) {
            eprintln!("strata-codegen: {error}");
            failures += 1;
        } else {
            println!(
                "strata-codegen: {} -> {} ({} files)",
                spec.module,
                module_out.display(),
                emitted.files.len()
            );
        }
    }

    if failures == 0 {
        println!(
            "strata-codegen: generate --all {} {} module(s)",
            if check { "checked" } else { "emitted" },
            specs.len()
        );
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "strata-codegen: {} module(s) failed ({} total)",
            failures,
            specs.len()
        );
        ExitCode::FAILURE
    }
}

fn doctor(args: Vec<String>) -> ExitCode {
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) if error == "help" => {
            usage();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("strata-codegen: {error}");
            return ExitCode::from(2);
        }
    };
    let root = options.root;
    let mut issues = Vec::new();

    match std::fs::read_to_string(root.join("audit/PINS.json")) {
        Ok(raw) => match serde_json::from_str::<serde_json::Value>(&raw) {
            Ok(pins) => {
                for key in ["engine", "nitro", "toolchain"] {
                    if pins.get(key).is_none() {
                        issues.push(format!("audit/PINS.json is missing `{key}`"));
                    }
                }
                let pnpm = pins
                    .pointer("/toolchain/pnpm")
                    .and_then(serde_json::Value::as_str);
                match std::fs::read_to_string(root.join("package.json"))
                    .ok()
                    .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
                    .and_then(|pkg| {
                        pkg.get("packageManager")
                            .and_then(serde_json::Value::as_str)
                            .map(ToOwned::to_owned)
                    }) {
                    Some(package_manager) => {
                        if let Some(pnpm) = pnpm {
                            if !package_manager.starts_with(&format!("pnpm@{pnpm}")) {
                                issues.push(format!(
                                    "packageManager `{package_manager}` does not match \
                                     audit/PINS.json pnpm `{pnpm}`"
                                ));
                            }
                        }
                    }
                    None => issues.push("package.json has no `packageManager`".to_string()),
                }
            }
            Err(error) => issues.push(format!("audit/PINS.json is invalid JSON: {error}")),
        },
        Err(error) => issues.push(format!("cannot read audit/PINS.json: {error}")),
    }

    if !root.join("Cargo.toml").is_file() {
        issues.push("Cargo.toml is missing".to_string());
    }

    match discover_specs(&root) {
        Ok(specs) => {
            for spec_path in &specs {
                match read_spec(spec_path) {
                    Ok((spec, _)) => {
                        println!(
                            "doctor: spec {} ok ({} methods)",
                            spec.module,
                            spec.methods.len()
                        );
                    }
                    Err(_) => issues.push(format!("spec {} does not compile", spec_path.display())),
                }
            }
            println!("doctor: root {}", root.display());
        }
        Err(error) => issues.push(error),
    }

    if issues.is_empty() {
        println!("doctor: ok");
        ExitCode::SUCCESS
    } else {
        for issue in issues {
            eprintln!("doctor: {issue}");
        }
        ExitCode::FAILURE
    }
}

fn read_spec(spec_path: &Path) -> Result<(strata_codegen::ModuleSpec, String), ExitCode> {
    let source = match std::fs::read_to_string(spec_path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!(
                "strata-codegen: cannot read {}: {error}",
                spec_path.display()
            );
            return Err(ExitCode::FAILURE);
        }
    };
    match compile(&source) {
        Ok(spec) => Ok((spec, source)),
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                eprintln!("{}:{}", spec_path.display(), diagnostic.render(&source));
            }
            Err(ExitCode::FAILURE)
        }
    }
}

fn write_emitted(emitted: &Emitted, out_dir: &Path) -> Result<(), String> {
    for (relative, contents) in &emitted.files {
        let target = out_dir.join(relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        std::fs::write(&target, contents)
            .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    }
    Ok(())
}

fn compare_emitted(emitted: &Emitted, out_dir: &Path) -> Vec<String> {
    let mut issues = Vec::new();
    for (relative, expected) in &emitted.files {
        let path = out_dir.join(relative);
        match std::fs::read_to_string(&path) {
            Ok(actual) if actual == *expected => {}
            Ok(_) => issues.push(format!("{}: drifted", path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                issues.push(format!("{}: missing", path.display()));
            }
            Err(error) => issues.push(format!("{}: {error}", path.display())),
        }
    }
    issues
}

fn same_emitted(left: &Emitted, right: &Emitted) -> bool {
    left.files.len() == right.files.len()
        && left
            .files
            .iter()
            .zip(&right.files)
            .all(|((left_path, left), (right_path, right))| {
                left_path == right_path && left == right
            })
}

fn discover_specs(root: &Path) -> Result<Vec<PathBuf>, String> {
    let packages = root.join("packages");
    if !packages.is_dir() {
        return Err(format!("{} is not a directory", packages.display()));
    }
    let mut specs = Vec::new();
    walk(&packages, &mut specs)?;
    specs.sort();
    Ok(specs)
}

fn walk(dir: &Path, specs: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", dir.display()))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("{}: {error}", path.display()))?;
        if file_type.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "node_modules" || name == "build" || name == ".turbo" {
                continue;
            }
            walk(&path, specs)?;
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
            specs.push(path);
        }
    }
    Ok(())
}
