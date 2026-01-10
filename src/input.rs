use crate::error::{GameError, Result};
use crate::game::Direction;
use std::io::{self, Read};

/// Represents a user command
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Move in specified direction
    Move(Direction),

    /// Quit the game
    Quit,
}

/// Parses user input into commands
pub struct InputParser;

impl InputParser {
    /// Parse a single character into a command
    pub fn parse(input: char) -> Result<Command> {
        match input {
            'q' | 'Q' => Ok(Command::Quit),
            c => Direction::from_char(c)
                .map(Command::Move)
                .ok_or(GameError::InvalidInput { received: c }),
        }
    }

    /// Read single character from stdin
    ///
    /// Flow:
    /// 1. Read one byte from stdin
    /// 2. Handle EOF (gracefully exit)
    /// 3. Handle I/O errors
    /// 4. Validate character is ASCII
    /// 5. Parse into Command
    pub fn read_command() -> Result<Option<Command>> {
        let mut buffer = [0; 1];
        match io::stdin().read_exact(&mut buffer) {
            Ok(_) => {
                let c = buffer[0] as char;

                // Validate ASCII printable character
                if !c.is_ascii() {
                    return Err(GameError::InvalidInput { received: c });
                }

                // Ignore whitespace (space, tab, newline)
                if c.is_whitespace() {
                    // Recursively read next character
                    return Self::read_command();
                }

                // Parse into command
                Self::parse(c).map(Some)
            }
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                // EOF reached: graceful exit
                Ok(None)
            }
            Err(e) => Err(GameError::IOError {
                reason: format!("stdin read failed: {}", e),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_moves() {
        assert_eq!(InputParser::parse('w'), Ok(Command::Move(Direction::Up)));
        assert_eq!(InputParser::parse('a'), Ok(Command::Move(Direction::Left)));
        assert_eq!(InputParser::parse('s'), Ok(Command::Move(Direction::Down)));
        assert_eq!(InputParser::parse('d'), Ok(Command::Move(Direction::Right)));
    }

    #[test]
    fn test_parse_quit_command() {
        assert_eq!(InputParser::parse('q'), Ok(Command::Quit));
        assert_eq!(InputParser::parse('Q'), Ok(Command::Quit));
    }

    #[test]
    fn test_parse_invalid_input() {
        match InputParser::parse('x') {
            Err(GameError::InvalidInput { received }) => assert_eq!(received, 'x'),
            _ => panic!("Expected InvalidInput error"),
        }
    }

    #[test]
    fn test_parse_case_insensitive() {
        assert_eq!(InputParser::parse('W'), Ok(Command::Move(Direction::Up)));
        assert_eq!(InputParser::parse('A'), Ok(Command::Move(Direction::Left)));
        assert_eq!(InputParser::parse('S'), Ok(Command::Move(Direction::Down)));
        assert_eq!(InputParser::parse('D'), Ok(Command::Move(Direction::Right)));
    }

    #[test]
    fn test_command_equality() {
        assert_eq!(
            Command::Move(Direction::Up),
            Command::Move(Direction::Up)
        );
        assert_ne!(Command::Move(Direction::Up), Command::Quit);
    }
}
