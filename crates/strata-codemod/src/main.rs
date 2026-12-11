//! `strata-codemod` CLI.

use std::path::PathBuf;
use std::process::ExitCode;

use strata_codemod::lift::{LiftOptions, lift_modules};
use strata_codemod::report::ModuleReport;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return ExitCode::from(2);
    }
    let command = args.remove(0);
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("strata-codemod: {error}");
            usage();
            return ExitCode::from(2);
        }
    };
    match command.as_str() {
        "inspect" => inspect(options),
        "lift" => lift(options),
        "--help" | "-h" | "help" => {
            usage();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("strata-codemod: unknown command `{other}`");
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!(
        "usage:\n  strata-codemod inspect [--root <repo>] [--module <name>]\n  \
         strata-codemod lift [--root <repo>] [--module <name>] [--write] [--force]"
    );
}

#[derive(Debug)]
struct Options {
    root: PathBuf,
    module: Option<String>,
    write: bool,
    force: bool,
}

fn parse_options(args: Vec<String>) -> Result<Options, String> {
    let mut options = Options {
        root: PathBuf::from("."),
        module: None,
        write: false,
        force: false,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => options.root = PathBuf::from(args.next().ok_or("--root needs a path")?),
            "--module" => options.module = Some(args.next().ok_or("--module needs a name")?),
            "--write" => options.write = true,
            "--force" => options.force = true,
            "--help" | "-h" => return Err("help".to_string()),
            other => return Err(format!("unexpected argument `{other}`")),
        }
    }
    Ok(options)
}

fn inspect(options: Options) -> ExitCode {
    let reports = match run(&options) {
        Ok(reports) => reports,
        Err(error) => {
            eprintln!("strata-codemod: {error}");
            return ExitCode::FAILURE;
        }
    };
    let summary = serde_json::json!({
        "modules": reports.len(),
        "methods": reports.iter().map(|report| report.methods.len()).sum::<usize>(),
        "unmapped": reports.iter().flat_map(|report| &report.methods)
            .filter(|method| method.status != "mapped").count(),
        "reports": reports,
    });
    match serde_json::to_string_pretty(&summary) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("strata-codemod: {error}");
            ExitCode::FAILURE
        }
    }
}

fn lift(options: Options) -> ExitCode {
    let reports = match run(&options) {
        Ok(reports) => reports,
        Err(error) => {
            eprintln!("strata-codemod: {error}");
            return ExitCode::FAILURE;
        }
    };
    if !options.write {
        println!(
            "{}",
            serde_json::to_string_pretty(&reports).unwrap_or_default()
        );
        return ExitCode::SUCCESS;
    }
    for report in &reports {
        let result = (|| -> Result<(), String> {
            let dir = options.root.join("packages/modules").join(&report.module);
            let spec_dir = dir.join("spec");
            std::fs::create_dir_all(&spec_dir).map_err(|error| error.to_string())?;
            std::fs::write(
                spec_dir.join(format!("{}.spec.ts", report.module)),
                &report.spec,
            )
            .map_err(|error| error.to_string())?;
            let migration_dir = options.root.join("migration").join(&report.module);
            std::fs::create_dir_all(&migration_dir).map_err(|error| error.to_string())?;
            std::fs::write(
                migration_dir.join("report.json"),
                serde_json::to_string_pretty(report).map_err(|error| error.to_string())? + "\n",
            )
            .map_err(|error| error.to_string())
        })();
        if let Err(error) = result {
            eprintln!("strata-codemod: {}: {error}", report.module);
            return ExitCode::FAILURE;
        }
    }
    println!(
        "strata-codemod: wrote {} spec/report pair(s)",
        reports.len()
    );
    ExitCode::SUCCESS
}

fn run(options: &Options) -> Result<Vec<ModuleReport>, String> {
    let modules_dir = options.root.join("packages/modules");
    if !modules_dir.is_dir() {
        return Err(format!("{} is not a directory", modules_dir.display()));
    }
    lift_modules(LiftOptions {
        root: &options.root,
        modules_dir: &modules_dir,
        only: options.module.as_deref(),
        force: options.force,
    })
}
