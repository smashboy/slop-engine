//! Provider conformance fixtures and reusable checks.
//!
//! Probe adapters translate these test operations to a provider's public engine contract.
//! This crate has no native provider dependencies.

mod contracts;
mod fixtures;
mod suites;

pub use contracts::*;
pub use fixtures::{FLOAT_TOLERANCE, Tolerance, audio_fixture, physics_fixture, render_fixture};
pub use suites::{
    CaseReport, CheckFailure, ConformanceReport, run_audio_suite, run_physics_suite,
    run_platform_suite, run_renderer_suite, run_world_suite,
};
