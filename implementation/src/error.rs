use std::fmt;

/// Main error type for the game
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    /// Invalid tile value (not a power of 2)
    InvalidTileValue(u32),

    /// Cannot merge tiles with different values
    InvalidMerge { tile1: u32, tile2: u32 },

    /// Move is not valid (board would not change)
    InvalidMove(String),

    /// No empty cells available for spawning
    NoEmptyCells,

    /// Input/output error
    IoError(String),

    /// Invalid command character
    InvalidCommand(char),

    /// Board index out of bounds
    OutOfBounds { row: usize, col: usize },
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GameError::InvalidTileValue(v) => {
                write!(f, "Invalid tile value: {}. Must be a power of 2.", v)
            }
            GameError::InvalidMerge { tile1, tile2 } => {
                write!(
                    f,
                    "Cannot merge tiles with different values: {} and {}",
                    tile1, tile2
                )
            }
            GameError::InvalidMove(dir) => {
                write!(f, "Invalid move: {}. Board would not change.", dir)
            }
            GameError::NoEmptyCells => {
                write!(f, "No empty cells available for spawning new tile")
            }
            GameError::IoError(msg) => write!(f, "I/O error: {}", msg),
            GameError::InvalidCommand(c) => {
                write!(f, "Invalid command: '{}'. Use w/a/s/d/q.", c)
            }
            GameError::OutOfBounds { row, col } => {
                write!(f, "Board index out of bounds: ({}, {})", row, col)
            }
        }
    }
}

impl std::error::Error for GameError {}

impl From<std::io::Error> for GameError {
    fn from(err: std::io::Error) -> Self {
        GameError::IoError(err.to_string())
    }
}

/// Convenience type alias
pub type GameResult<T> = Result<T, GameError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = GameError::InvalidTileValue(3);
        assert!(format!("{}", err).contains("Invalid tile value: 3"));

        let err = GameError::InvalidMerge { tile1: 2, tile2: 4 };
        assert!(format!("{}", err).contains("Cannot merge"));

        let err = GameError::InvalidMove("left".to_string());
        assert!(format!("{}", err).contains("Invalid move"));

        let err = GameError::NoEmptyCells;
        assert!(format!("{}", err).contains("No empty cells"));

        let err = GameError::IoError("test".to_string());
        assert!(format!("{}", err).contains("I/O error"));

        let err = GameError::InvalidCommand('x');
        assert!(format!("{}", err).contains("Invalid command"));

        let err = GameError::OutOfBounds { row: 5, col: 5 };
        assert!(format!("{}", err).contains("out of bounds"));
    }

    #[test]
    fn test_error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::Other, "test error");
        let game_err: GameError = io_err.into();
        assert!(matches!(game_err, GameError::IoError(_)));
    }

    #[test]
    fn test_error_source() {
        let err = GameError::InvalidTileValue(3);
        assert!(std::error::Error::source(&err).is_none());
    }
}
