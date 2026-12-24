use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_engine-cli"))
}

#[test]
fn help_lists_project_validation_and_perf_commands() {
    let output = cli().arg("--help").output().expect("run CLI help");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 help");
    assert!(stdout.contains("project validate"));
    assert!(stdout.contains("perf report"));
}

#[test]
fn validates_checked_in_example_project() {
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/minimal-project/project.toml");
    let output = cli()
        .args(["project", "validate"])
        .arg(project)
        .output()
        .expect("run project validation");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(stdout.contains("Validated 'Open World Blockout'"));
    assert!(stdout.contains("project_validation took"));
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 logs");
    let logs = format!("{stdout}\n{stderr}");
    assert!(logs.contains("subsystem=\"assets\""));
    assert!(logs.contains("operation=\"project_validate\""));
}

#[test]
fn perf_report_explains_runtime_timing_boundary() {
    let output = cli()
        .args(["perf", "report"])
        .output()
        .expect("run perf report");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    assert!(stdout.contains("No game runtime is composed"));
    assert!(stdout.contains("RuntimePerformance"));
}
