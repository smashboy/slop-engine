//! Composition root for the engine runtime.
//!
//! Runtime wiring belongs here; subsystem crates must not depend on this crate.

use std::time::Duration;

use engine_core::{EngineError, EngineResult, time::FixedTime};

/// Converts irregular frame durations into zero or more fixed simulation ticks.
///
/// Any leftover duration is retained for the next call, so tick count depends
/// on total elapsed time rather than frame partitioning. There is no catch-up
/// cap in this initial driver; a production host may need one to bound work.
#[derive(Clone, Debug)]
pub struct FixedTickDriver {
    step: Duration,
    accumulator: Duration,
    time: FixedTime,
}

impl FixedTickDriver {
    /// Create a driver for a positive fixed step, such as 1/60 second.
    pub fn new(step: Duration) -> EngineResult<Self> {
        if step.is_zero() {
            return Err(EngineError::new(
                "fixed simulation step must be greater than zero",
            ));
        }
        Ok(Self {
            step,
            accumulator: Duration::ZERO,
            time: FixedTime::default(),
        })
    }

    /// Add real frame time and return the number of fixed ticks now due.
    pub fn advance(&mut self, frame_delta: Duration) -> usize {
        self.accumulator = self.accumulator.saturating_add(frame_delta);
        let mut ticks = 0;
        while self.accumulator >= self.step {
            self.accumulator -= self.step;
            self.time.advance_tick(self.step);
            ticks += 1;
        }
        ticks
    }

    /// The configured fixed simulation step.
    #[must_use]
    pub const fn step(&self) -> Duration {
        self.step
    }

    /// Fixed simulation time after all emitted ticks.
    #[must_use]
    pub const fn time(&self) -> FixedTime {
        self.time
    }

    /// Real time currently buffered toward the next tick.
    #[must_use]
    pub const fn remainder(&self) -> Duration {
        self.accumulator
    }
}
