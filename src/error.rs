use std::fmt::{Display, Formatter, Result as FmtResult};

/// Comprehensive error type for game operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    /// No valid moves available in current board state
    NoValidMoves { reason: String },

    /// Attempted invalid direction or malformed input
    InvalidMove { reason: String },

    /// Input parsing failed (invalid command)
    InvalidInput { received: char },

    /// Board state inconsistency with context
    InvalidBoardState { reason: String },

    /// IO error reading from stdin
    IOError { reason: String },
}

impl Display for GameError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            GameError::NoValidMoves { reason } => write!(f, "Move failed: {}", reason),
            GameError::InvalidMove { reason } => write!(f, "Invalid move: {}", reason),
            GameError::InvalidInput { received } =>
                write!(f, "Invalid input '{}': use w/a/s/d or q", received),
            GameError::InvalidBoardState { reason } => write!(f, "Internal error: {}", reason),
            GameError::IOError { reason } => write!(f, "Input error: {}", reason),
        }
    }
}

impl std::error::Error for GameError {}

pub type Result<T> = std::result::Result<T, GameError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = GameError::NoValidMoves { reason: "test".to_string() };
        assert_eq!(err.to_string(), "Move failed: test");
    }

    #[test]
    fn test_invalid_input_error() {
        let err = GameError::InvalidInput { received: 'x' };
        assert!(err.to_string().contains("Invalid input"));
    }
}
