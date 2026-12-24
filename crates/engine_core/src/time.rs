//! Engine time values with separate real, simulation, and world-time meanings.

use std::time::Duration;

use crate::{EngineError, EngineResult};

/// Real elapsed time observed between frames and since runtime start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameTime {
    delta: Duration,
    elapsed: Duration,
}

impl FrameTime {
    /// Record a frame's real elapsed duration.
    pub fn advance(&mut self, delta: Duration) {
        self.delta = delta;
        self.elapsed = self.elapsed.saturating_add(delta);
    }

    /// Real duration since the previous frame was recorded.
    #[must_use]
    pub const fn delta(self) -> Duration {
        self.delta
    }

    /// Real duration since this clock was created/reset.
    #[must_use]
    pub const fn elapsed(self) -> Duration {
        self.elapsed
    }
}

/// Fixed-step simulation time, measured in completed ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FixedTime {
    tick: u64,
    elapsed: Duration,
}

impl FixedTime {
    /// Mark one fixed simulation step as complete.
    pub fn advance_tick(&mut self, step: Duration) {
        self.tick = self.tick.saturating_add(1);
        self.elapsed = self.elapsed.saturating_add(step);
    }

    /// Number of completed fixed simulation steps.
    #[must_use]
    pub const fn tick(self) -> u64 {
        self.tick
    }

    /// Simulation duration represented by completed steps.
    #[must_use]
    pub const fn elapsed(self) -> Duration {
        self.elapsed
    }
}

/// In-game elapsed time. It advances from real time using a scalar multiplier.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldTime {
    elapsed_seconds: f64,
}

/// Configuration for a repeating 24-hour in-game clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldClockConfig {
    /// Real duration of one complete in-game day at scale 1.
    pub real_day_length: Duration,
    /// Initial in-game hour in `[0, 24)`.
    pub start_hour: f64,
}

/// Deterministic time-of-day clock with pause and acceleration controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldClock {
    config: WorldClockConfig,
    hour: f64,
    time_scale: f64,
}

impl WorldClock {
    /// Create a clock with a positive day length and valid start hour.
    pub fn new(config: WorldClockConfig) -> EngineResult<Self> {
        if config.real_day_length.is_zero() {
            return Err(EngineError::new(
                "world clock day length must be greater than zero",
            ));
        }
        if !config.start_hour.is_finite() || !(0.0..24.0).contains(&config.start_hour) {
            return Err(EngineError::new(
                "world clock start hour must be finite and in [0, 24)",
            ));
        }
        Ok(Self {
            config,
            hour: config.start_hour,
            time_scale: 1.0,
        })
    }

    /// Advance by real elapsed time, scaled into in-game hours.
    pub fn advance(&mut self, real_delta: Duration) {
        let hours_per_second = 24.0 / self.config.real_day_length.as_secs_f64();
        self.hour = (self.hour + real_delta.as_secs_f64() * hours_per_second * self.time_scale)
            .rem_euclid(24.0);
    }

    /// Set zero to pause, or a positive multiplier to accelerate time.
    pub fn set_time_scale(&mut self, scale: f64) -> EngineResult<()> {
        if !scale.is_finite() || !(0.0..=1_000_000.0).contains(&scale) {
            return Err(EngineError::new(
                "world clock time scale must be finite and in [0, 1,000,000]",
            ));
        }
        self.time_scale = scale;
        Ok(())
    }

    /// Current in-game hour in `[0, 24)`.
    #[must_use]
    pub const fn hour(self) -> f64 {
        self.hour
    }

    /// Current time scale; zero means paused.
    #[must_use]
    pub const fn time_scale(self) -> f64 {
        self.time_scale
    }

    /// Original clock configuration.
    #[must_use]
    pub const fn config(self) -> WorldClockConfig {
        self.config
    }
}

impl WorldTime {
    /// Advance world time by real elapsed time times `acceleration`.
    ///
    /// Zero pauses world time. Negative and non-finite multipliers are rejected.
    pub fn advance(&mut self, real_delta: Duration, acceleration: f64) -> EngineResult<()> {
        if !acceleration.is_finite() || acceleration < 0.0 {
            return Err(EngineError::new(format!(
                "world-time acceleration must be finite and non-negative, got {acceleration}"
            )));
        }
        self.elapsed_seconds += real_delta.as_secs_f64() * acceleration;
        Ok(())
    }

    /// In-game elapsed seconds since this clock was created/reset.
    #[must_use]
    pub const fn elapsed_seconds(self) -> f64 {
        self.elapsed_seconds
    }
}
