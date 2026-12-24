use std::time::Duration;

use engine_runtime::FrameDiagnostics;

#[test]
fn frame_diagnostics_reports_frame_time_and_instantaneous_fps() {
    let mut diagnostics = FrameDiagnostics::default();
    diagnostics.observe(Duration::from_millis(20));
    assert_eq!(diagnostics.frame_delta(), Duration::from_millis(20));
    assert_eq!(diagnostics.frame_time_ms(), 20.0);
    assert_eq!(diagnostics.frames_per_second(), 50.0);

    diagnostics.observe(Duration::ZERO);
    assert_eq!(diagnostics.frames_per_second(), 0.0);
}
