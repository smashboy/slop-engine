use std::error::Error;
use std::fmt::{Display, Formatter};

/// A recoverable engine error with a human-readable description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    message: String,
}

impl EngineError {
    /// Creates an error from a message that should help locate the failure.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// Returns the error description.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for EngineError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for EngineError {}

/// Result type used by engine operations that can fail.
pub type EngineResult<T> = Result<T, EngineError>;

#[cfg(test)]
mod tests {
    use super::EngineError;

    #[test]
    fn displays_its_actionable_message() {
        let error = EngineError::new("asset 'town.toml': missing schema_version");
        assert_eq!(
            error.to_string(),
            "asset 'town.toml': missing schema_version"
        );
    }
}
