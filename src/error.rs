//! Error types for the node editor.
//!
//! This module provides structured error types for operations that can fail,
//! replacing the previous `String` error types with proper enums that allow
//! programmatic error handling.

use std::fmt;
use std::io;

use crate::types::{InputPinId, LinkId, NodeId, OutputPinId};

/// Errors that can occur when working with the node editor.
#[derive(Debug)]
pub enum Error {
    /// File I/O error (reading/writing files).
    Io(io::Error),

    /// INI parsing error (malformed format, invalid values).
    Parse(ParseError),

    /// Invalid state operation (node/pin/link not found).
    InvalidState(StateError),
}

/// Errors during INI file parsing.
#[derive(Debug, Clone)]
pub struct ParseError {
    /// Line number where the error occurred (1-indexed).
    pub line: usize,
    /// Description of what went wrong.
    pub message: String,
}

impl ParseError {
    /// Creates a new parse error at the given line.
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

/// Errors related to editor state.
#[derive(Debug, Clone)]
pub enum StateError {
    /// Node not found with the given ID.
    NodeNotFound(NodeId),

    /// Input pin not found with the given ID.
    InputPinNotFound(InputPinId),

    /// Output pin not found with the given ID.
    OutputPinNotFound(OutputPinId),

    /// Link not found with the given ID.
    LinkNotFound(LinkId),

    /// Invalid operation in current state.
    InvalidOperation {
        /// The operation that was attempted.
        operation: &'static str,
        /// Description of the current state that prevents the operation.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "I/O error: {}", e),
            Error::Parse(e) => write!(f, "Parse error at line {}: {}", e.line, e.message),
            Error::InvalidState(e) => write!(f, "{}", e),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StateError::NodeNotFound(id) => write!(f, "node {} not found", id.get()),
            StateError::InputPinNotFound(id) => write!(f, "input pin {} not found", id.get()),
            StateError::OutputPinNotFound(id) => write!(f, "output pin {} not found", id.get()),
            StateError::LinkNotFound(id) => write!(f, "link {} not found", id.get()),
            StateError::InvalidOperation { operation, reason } => {
                write!(f, "cannot {}: {}", operation, reason)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl std::error::Error for ParseError {}
impl std::error::Error for StateError {}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<ParseError> for Error {
    fn from(e: ParseError) -> Self {
        Error::Parse(e)
    }
}

impl From<StateError> for Error {
    fn from(e: StateError) -> Self {
        Error::InvalidState(e)
    }
}

/// Result type alias for node editor operations.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display() {
        let parse_err = Error::Parse(ParseError::new(5, "invalid coordinate"));
        assert_eq!(format!("{}", parse_err), "Parse error at line 5: invalid coordinate");

        let io_err = Error::Io(io::Error::new(io::ErrorKind::NotFound, "file not found"));
        assert!(format!("{}", io_err).contains("file not found"));

        let state_err = Error::InvalidState(StateError::NodeNotFound(NodeId::new(42)));
        assert_eq!(format!("{}", state_err), "node 42 not found");
    }

    #[test]
    fn error_from_io() {
        let io_err = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err: Error = io_err.into();
        assert!(matches!(err, Error::Io(_)));
    }

    #[test]
    fn parse_error_new() {
        let err = ParseError::new(10, "expected '='");
        assert_eq!(err.line, 10);
        assert_eq!(err.message, "expected '='");
    }
}
