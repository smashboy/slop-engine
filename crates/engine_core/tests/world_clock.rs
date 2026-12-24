use std::time::Duration;

use engine_core::time::{WorldClock, WorldClockConfig};

fn make_clock() -> WorldClock {
    WorldClock::new(WorldClockConfig {
        real_day_length: Duration::from_secs(240),
        start_hour: 6.0,
    })
    .expect("valid world clock")
}

#[test]
fn world_clock_advances_wraps_pauses_and_accelerates_deterministically() {
    let mut clock = make_clock();
    clock.advance(Duration::from_secs(60));
    assert_eq!(clock.hour(), 12.0);

    clock.set_time_scale(0.0).unwrap();
    clock.advance(Duration::from_secs(60));
    assert_eq!(clock.hour(), 12.0);

    clock.set_time_scale(2.0).unwrap();
    clock.advance(Duration::from_secs(240));
    assert_eq!(clock.hour(), 12.0);
}

#[test]
fn world_clock_rejects_invalid_configuration_and_scale() {
    assert!(
        WorldClock::new(WorldClockConfig {
            real_day_length: Duration::ZERO,
            start_hour: 0.0
        })
        .is_err()
    );
    assert!(
        WorldClock::new(WorldClockConfig {
            real_day_length: Duration::from_secs(10),
            start_hour: 24.0
        })
        .is_err()
    );
    assert!(make_clock().set_time_scale(f64::NAN).is_err());
    assert!(make_clock().set_time_scale(-1.0).is_err());
    assert!(make_clock().set_time_scale(f64::MAX).is_err());
}
