use std::process::Command;

#[test]
fn headless_host_runs() {
    let output = Command::new(env!("CARGO_BIN_EXE_engine-host"))
        .output()
        .expect("headless host should start");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).expect("host output should be UTF-8"),
        "Engine headless host advanced 16 ms\n"
    );
    assert!(output.stderr.is_empty());
}
