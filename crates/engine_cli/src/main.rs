use std::{path::PathBuf, process::ExitCode};

use engine_assets::load_project;
use engine_runtime::ScopeTimer;

const HELP: &str = "Open World Engine developer CLI\n\nUSAGE:\n  engine-cli --help\n  engine-cli project validate <project.toml>\n  engine-cli perf report\n\nCOMMANDS:\n  project validate   Parse and validate a versioned project manifest\n  perf report        Describe available frame/fixed-tick runtime timing data\n";

fn main() -> ExitCode {
    let _ = tracing_subscriber::fmt()
        .with_target(false)
        .without_time()
        .compact()
        .try_init();

    match run(std::env::args_os().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(subsystem = "cli", error = %error, "command failed");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<std::ffi::OsString>) -> Result<(), String> {
    match args.as_slice() {
        [] => {
            print!("{HELP}");
            Ok(())
        }
        [flag] if flag == "--help" || flag == "-h" || flag == "help" => {
            print!("{HELP}");
            Ok(())
        }
        [group, action, path] if group == "project" && action == "validate" => {
            validate_project(PathBuf::from(path))
        }
        [group, action] if group == "perf" && action == "report" => {
            print_perf_report();
            Ok(())
        }
        _ => Err("unknown or incomplete command; run 'engine-cli --help'".to_owned()),
    }
}

fn validate_project(path: PathBuf) -> Result<(), String> {
    let timer = ScopeTimer::start("project_validation");
    let project = load_project(&path)?;
    let measurement = timer.finish();
    tracing::info!(
        subsystem = "assets",
        operation = "project_validate",
        path = %path.display(),
        project_id = %project.id,
        assets = project.assets.len(),
        elapsed_us = measurement.elapsed.as_micros(),
        "project validation passed"
    );
    println!(
        "Validated '{}' ({} asset(s)); project_validation took {} us.",
        project.name,
        project.assets.len(),
        measurement.elapsed.as_micros()
    );
    Ok(())
}

fn print_perf_report() {
    println!("Runtime performance report");
    println!("No game runtime is composed by this CLI yet.");
    println!(
        "The host can record frame and fixed-tick durations with engine_runtime::RuntimePerformance."
    );
    println!(
        "Measured scope available in this CLI: project_validation (see project validate output)."
    );
}
