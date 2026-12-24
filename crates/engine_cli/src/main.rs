use std::{path::PathBuf, process::ExitCode};

use engine_assets::load_project;
use engine_runtime::ScopeTimer;
use engine_world::{CellCoord, CellDimensions, CellRegistry, CellSourceMetadata, WorldId};

const HELP: &str = "Open World Engine developer CLI\n\nUSAGE:\n  engine-cli --help\n  engine-cli project validate <project.toml>\n  engine-cli world cell <world-id> <cell-x> <cell-z> <width-m> <depth-m>\n  engine-cli perf report\n\nCOMMANDS:\n  project validate   Parse and validate a versioned project manifest\n  world cell         Inspect a stable cell ID, bounds, and source count\n  perf report        Describe available frame/fixed-tick runtime timing data\n";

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
        [group, action, world_id, x, z, width, depth] if group == "world" && action == "cell" => {
            inspect_cell(world_id, x, z, width, depth)
        }
        _ => Err("unknown or incomplete command; run 'engine-cli --help'".to_owned()),
    }
}

fn inspect_cell(
    world_id: &std::ffi::OsStr,
    x: &std::ffi::OsStr,
    z: &std::ffi::OsStr,
    width: &std::ffi::OsStr,
    depth: &std::ffi::OsStr,
) -> Result<(), String> {
    let parse = |value: &std::ffi::OsStr, field: &str| {
        value
            .to_str()
            .ok_or_else(|| format!("{field} must be valid UTF-8"))?
            .parse::<f64>()
            .map_err(|error| format!("{field} must be numeric: {error}"))
    };
    let parse_index = |value: &std::ffi::OsStr, field: &str| {
        value
            .to_str()
            .ok_or_else(|| format!("{field} must be valid UTF-8"))?
            .parse::<i64>()
            .map_err(|error| format!("{field} must be an integer: {error}"))
    };
    let world = WorldId::new(
        world_id
            .to_str()
            .ok_or_else(|| "world ID must be valid UTF-8".to_owned())?,
    )
    .map_err(|error| error.to_string())?;
    let coord = CellCoord {
        x: parse_index(x, "cell x")?,
        z: parse_index(z, "cell z")?,
    };
    let dimensions = CellDimensions::new(parse(width, "cell width")?, parse(depth, "cell depth")?)
        .map_err(|error| error.to_string())?;
    let mut registry = CellRegistry::new(world, dimensions);
    let (cell_id, source_count) = {
        let cell = registry
            .register(coord, CellSourceMetadata::default())
            .map_err(|error| error.to_string())?;
        (cell.id.clone(), cell.source.references.len())
    };
    let bounds = registry.bounds(coord).map_err(|error| error.to_string())?;
    tracing::info!(
        subsystem = "world",
        operation = "inspect_cell",
        cell_id = ?cell_id,
        "world cell inspected"
    );
    println!(
        "Cell {} at ({}, {}): X [{}, {}) m, Z [{}, {}) m; {} source reference(s).",
        cell_id.world.as_str(),
        coord.x,
        coord.z,
        bounds.min_x_m,
        bounds.max_x_m,
        bounds.min_z_m,
        bounds.max_z_m,
        source_count
    );
    Ok(())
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
