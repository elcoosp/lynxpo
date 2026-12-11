//! `strata-prebuild` CLI.
//!
//! ```text
//! strata-prebuild generate [--root <dir>] [--config <path>] [--out <dir>]
//! strata-prebuild check    [--root <dir>] [--config <path>] [--out <dir>]
//! ```
//!
//! Defaults: root `.`, config `<root>/strata.config.json`,
//! out `<root>/apps/prebuild`.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        usage();
        return ExitCode::from(2);
    };
    let options = match parse_options(&args[1..]) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("strata-prebuild: {error}");
            usage();
            return ExitCode::from(2);
        }
    };
    let root = options.root.clone();
    let config_path = options
        .config
        .clone()
        .unwrap_or_else(|| root.join("strata.config.json"));
    let out_dir = options
        .out
        .clone()
        .unwrap_or_else(|| root.join("apps/prebuild"));

    let config = match strata_prebuild::Config::load(&config_path) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    match command.as_str() {
        "generate" | "gen" => match strata_prebuild::generate(&root, &config, &out_dir) {
            Ok(written) => {
                for path in written {
                    println!("strata-prebuild: wrote {}", path.display());
                }
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        "check" => match strata_prebuild::check(&root, &config, &out_dir) {
            Ok(drifted) if drifted.is_empty() => {
                println!("strata-prebuild: check clean");
                ExitCode::SUCCESS
            }
            Ok(drifted) => {
                for path in &drifted {
                    eprintln!("strata-prebuild: drifted {}", path.display());
                }
                eprintln!("strata-prebuild: run `strata-prebuild generate` to refresh");
                ExitCode::FAILURE
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        other => {
            eprintln!("strata-prebuild: unknown command `{other}`");
            usage();
            ExitCode::from(2)
        }
    }
}

fn usage() {
    eprintln!(
        "usage:\n  strata-prebuild generate [--root <dir>] [--config <path>] [--out <dir>]\n  \
         strata-prebuild check    [--root <dir>] [--config <path>] [--out <dir>]"
    );
}

#[derive(Default)]
struct Options {
    root: PathBuf,
    config: Option<PathBuf>,
    out: Option<PathBuf>,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        root: PathBuf::from("."),
        config: None,
        out: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--root" => {
                index += 1;
                options.root =
                    PathBuf::from(args.get(index).ok_or("--root requires a path")?.clone());
            }
            "--config" => {
                index += 1;
                options.config = Some(PathBuf::from(
                    args.get(index).ok_or("--config requires a path")?.clone(),
                ));
            }
            "--out" => {
                index += 1;
                options.out = Some(PathBuf::from(
                    args.get(index).ok_or("--out requires a path")?.clone(),
                ));
            }
            "-h" | "--help" | "help" => return Err("help".to_string()),
            other => return Err(format!("unknown argument `{other}`")),
        }
        index += 1;
    }
    Ok(options)
}
