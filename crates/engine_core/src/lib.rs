//! Foundational engine contracts shared by domain systems and platform adapters.
//!
//! Module map:
//! - [`error`] defines the common recoverable error and result convention.

pub mod error;
pub mod event;
pub mod spatial;
pub mod time;

pub use error::{EngineError, EngineResult};
