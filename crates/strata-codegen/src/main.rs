//! CLI for `strata-codegen` v0: `strata-codegen <spec.ts> --out <dir>`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use strata_codegen::{compile, emit};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut spec_path: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" | "-o" => out_dir = args.next().map(PathBuf::from),
            "--help" | "-h" => {
                eprintln!("usage: strata-codegen <spec.ts> --out <dir>");
                return ExitCode::SUCCESS;
            }
            other => spec_path = Some(PathBuf::from(other)),
        }
    }

    let (Some(spec_path), Some(out_dir)) = (spec_path, out_dir) else {
        eprintln!("usage: strata-codegen <spec.ts> --out <dir>");
        return ExitCode::from(2);
    };

    let source = match std::fs::read_to_string(&spec_path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!(
                "strata-codegen: cannot read {}: {error}",
                spec_path.display()
            );
            return ExitCode::FAILURE;
        }
    };

    let spec = match compile(&source) {
        Ok(spec) => spec,
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                eprintln!("{}:{}", spec_path.display(), diagnostic.render(&source));
            }
            return ExitCode::FAILURE;
        }
    };

    let emitted = emit(&spec);
    for (relative, contents) in &emitted.files {
        let target = out_dir.join(relative);
        if let Some(parent) = target.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                eprintln!(
                    "strata-codegen: cannot create {}: {error}",
                    parent.display()
                );
                return ExitCode::FAILURE;
            }
        }
        if let Err(error) = std::fs::write(&target, contents) {
            eprintln!("strata-codegen: cannot write {}: {error}", target.display());
            return ExitCode::FAILURE;
        }
    }

    println!(
        "strata-codegen: compiled {} ({} methods) -> {} files in {}",
        spec.module,
        spec.methods.len(),
        emitted.files.len(),
        display(&out_dir),
    );
    ExitCode::SUCCESS
}

fn display(path: &Path) -> String {
    path.display().to_string()
}
