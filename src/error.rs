use std::fmt;

/// Errors that can occur during game operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    /// The requested move would not change the board state
    InvalidMove,
    /// The input character is not a recognized command
    InvalidInput(char),
    /// Input was empty
    EmptyInput,
    /// IO error occurred
    IoError(String),
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::InvalidMove => {
                write!(f, "Invalid move: tiles cannot slide in that direction")
            }
            GameError::InvalidInput(c) => {
                write!(f, "Invalid input '{}': use w/a/s/d to move or q to quit", c)
            }
            GameError::EmptyInput => write!(f, "No input received"),
            GameError::IoError(msg) => write!(f, "IO error: {}", msg),
        }
    }
}

impl std::error::Error for GameError {}

impl From<std::io::Error> for GameError {
    fn from(err: std::io::Error) -> Self {
        GameError::IoError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        assert_eq!(
            format!("{}", GameError::InvalidMove),
            "Invalid move: tiles cannot slide in that direction"
        );
        assert_eq!(
            format!("{}", GameError::InvalidInput('x')),
            "Invalid input 'x': use w/a/s/d to move or q to quit"
        );
        assert_eq!(format!("{}", GameError::EmptyInput), "No input received");
        assert_eq!(
            format!("{}", GameError::IoError("test".to_string())),
            "IO error: test"
        );
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let game_err: GameError = io_err.into();
        assert!(matches!(game_err, GameError::IoError(_)));
    }
}
