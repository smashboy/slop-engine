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
