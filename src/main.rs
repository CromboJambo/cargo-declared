use cargo_declared::{CargoDeclared, Error};
use clap::Parser;
use std::path::PathBuf;

/// Audit the gap between declared and compiled dependencies
#[derive(Parser, Debug)]
#[command(name = "cargo-declared")]
#[command(about = "Audit the gap between declared and compiled dependencies", long_about = None)]
struct Cli {
    /// Path to the Cargo.toml file or project directory
    #[arg(short, long, value_name = "PATH")]
    path: Option<PathBuf>,

    /// Output in JSON format
    #[arg(short, long)]
    json: bool,
}

fn main() {
    // Support `cargo declared` subcommand form: cargo passes "declared" as argv[1]
    let args: Vec<String> = std::env::args().collect();
    let args = if args.get(1).map(String::as_str) == Some("declared") {
        &args[1..]
    } else {
        &args[..]
    };
    let cli = Cli::parse_from(args);

    let result = if cli.json {
        run_json(cli.path)
    } else {
        run_human(cli.path)
    };

    match result {
        Ok(output) => {
            println!("{}", output);
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn run_human(path: Option<PathBuf>) -> Result<String, Error> {
    let tool = path.map_or_else(CargoDeclared::new, |path| {
        CargoDeclared::new().with_path(path)
    });
    tool.run_human()
}

fn run_json(path: Option<PathBuf>) -> Result<String, Error> {
    let tool = path.map_or_else(CargoDeclared::new, |path| {
        CargoDeclared::new().with_path(path)
    });
    tool.run_json()
}
