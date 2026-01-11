use crate::error::{GameError, GameResult};
use crate::game::Direction;
use std::io::{self, Read};

/// Command that the user can issue
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Move(Direction),
    Quit,
}

/// Reads a single character command from stdin
pub fn read_command() -> GameResult<Command> {
    let mut buffer = [0; 1];
    io::stdin()
        .read_exact(&mut buffer)
        .map_err(|e| GameError::IoError(e.to_string()))?;

    parse_command(buffer[0] as char)
}

/// Parses a character into a command
pub fn parse_command(c: char) -> GameResult<Command> {
    match c.to_ascii_lowercase() {
        'w' => Ok(Command::Move(Direction::Up)),
        'a' => Ok(Command::Move(Direction::Left)),
        's' => Ok(Command::Move(Direction::Down)),
        'd' => Ok(Command::Move(Direction::Right)),
        'q' => Ok(Command::Quit),
        _ => Err(GameError::InvalidCommand(c)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_commands() {
        assert_eq!(parse_command('w').unwrap(), Command::Move(Direction::Up));
        assert_eq!(
            parse_command('a').unwrap(),
            Command::Move(Direction::Left)
        );
        assert_eq!(
            parse_command('s').unwrap(),
            Command::Move(Direction::Down)
        );
        assert_eq!(
            parse_command('d').unwrap(),
            Command::Move(Direction::Right)
        );
        assert_eq!(parse_command('q').unwrap(), Command::Quit);
    }

    #[test]
    fn test_parse_case_insensitive() {
        assert_eq!(parse_command('W').unwrap(), Command::Move(Direction::Up));
        assert_eq!(
            parse_command('A').unwrap(),
            Command::Move(Direction::Left)
        );
        assert_eq!(
            parse_command('S').unwrap(),
            Command::Move(Direction::Down)
        );
        assert_eq!(
            parse_command('D').unwrap(),
            Command::Move(Direction::Right)
        );
        assert_eq!(parse_command('Q').unwrap(), Command::Quit);
    }

    #[test]
    fn test_parse_invalid_command() {
        assert!(parse_command('x').is_err());
        assert!(parse_command('1').is_err());
        assert!(parse_command(' ').is_err());
    }

    #[test]
    fn test_invalid_command_error_type() {
        match parse_command('x') {
            Err(GameError::InvalidCommand('x')) => (),
            _ => panic!("Expected InvalidCommand error"),
        }
    }
}
