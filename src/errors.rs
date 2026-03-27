//! Error types for the parser

use std::fmt;

/// Custom error type for parsing operations
#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
}

impl ParseError {
    /// Create a new parse error
    pub fn new(message: &str) -> Self {
        ParseError {
            message: message.to_string(),
        }
    }

    /// Create an error with context
    pub fn with_context(message: &str, context: &str) -> Self {
        ParseError {
            message: format!("{}: {}", message, context),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ParseError: {}", self.message)
    }
}

impl std::error::Error for ParseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_error() {
        let err = ParseError::new("test error");
        assert_eq!(err.message, "test error");
        assert_eq!(err.to_string(), "ParseError: test error");
    }
}
