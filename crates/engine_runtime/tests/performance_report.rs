use std::time::Duration;

use engine_runtime::{RuntimePerformance, ScopeTimer};

#[test]
fn runtime_performance_summarizes_frames_and_fixed_ticks() {
    let mut performance = RuntimePerformance::default();
    performance.record_frame(Duration::from_millis(14));
    performance.record_frame(Duration::from_millis(18));
    performance.record_fixed_tick(Duration::from_millis(2));
    performance.record_fixed_tick(Duration::from_millis(3));

    assert_eq!(performance.frames.samples, 2);
    assert_eq!(performance.frames.last, Duration::from_millis(18));
    assert_eq!(performance.frames.maximum, Duration::from_millis(18));
    assert_eq!(
        performance.frames.average(),
        Some(Duration::from_millis(16))
    );
    assert_eq!(performance.fixed_ticks.samples, 2);
    assert_eq!(performance.fixed_ticks.maximum, Duration::from_millis(3));
}

#[test]
fn scoped_timer_produces_a_named_measurement() {
    let measurement = ScopeTimer::start("test_scope").finish();
    assert_eq!(measurement.scope, "test_scope");
}
