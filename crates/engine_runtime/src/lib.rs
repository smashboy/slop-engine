//! Composition root for the engine runtime.
//!
//! Runtime wiring belongs here; subsystem crates must not depend on this crate.

use std::time::{Duration, Instant};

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

/// Elapsed time measured for one named scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopeMeasurement {
    /// Stable label supplied by the caller.
    pub scope: &'static str,
    /// Measured wall-clock duration.
    pub elapsed: Duration,
}

/// A lightweight wall-clock timer for a named synchronous scope.
#[derive(Debug)]
pub struct ScopeTimer {
    scope: &'static str,
    started: Instant,
}

impl ScopeTimer {
    /// Start measuring a scope. Call [`finish`](Self::finish) to obtain a sample.
    #[must_use]
    pub fn start(scope: &'static str) -> Self {
        Self {
            scope,
            started: Instant::now(),
        }
    }

    /// Stop the timer and return its measured duration.
    #[must_use]
    pub fn finish(self) -> ScopeMeasurement {
        ScopeMeasurement {
            scope: self.scope,
            elapsed: self.started.elapsed(),
        }
    }
}

/// Aggregate timing values that a running host can report for frames and ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimingSummary {
    /// Number of recorded samples.
    pub samples: u64,
    /// Last recorded sample duration.
    pub last: Duration,
    /// Longest recorded sample duration.
    pub maximum: Duration,
    /// Sum of recorded durations, saturating at `Duration::MAX`.
    pub total: Duration,
}

impl TimingSummary {
    fn record(&mut self, sample: Duration) {
        self.samples = self.samples.saturating_add(1);
        self.last = sample;
        self.maximum = self.maximum.max(sample);
        self.total = self.total.saturating_add(sample);
    }

    /// Arithmetic mean of recorded sample durations, or `None` without samples.
    #[must_use]
    pub fn average(self) -> Option<Duration> {
        (self.samples > 0)
            .then(|| Duration::from_secs_f64(self.total.as_secs_f64() / self.samples as f64))
    }
}

/// Frame and fixed-tick timings supplied by the running host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuntimePerformance {
    /// Recorded full-frame work durations.
    pub frames: TimingSummary,
    /// Recorded individual fixed-tick work durations.
    pub fixed_ticks: TimingSummary,
}

impl RuntimePerformance {
    /// Record the measured duration of one complete frame's runtime work.
    pub fn record_frame(&mut self, elapsed: Duration) {
        self.frames.record(elapsed);
    }

    /// Record the measured duration of one complete fixed simulation tick.
    pub fn record_fixed_tick(&mut self, elapsed: Duration) {
        self.fixed_ticks.record(elapsed);
    }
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
