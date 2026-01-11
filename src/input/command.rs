use std::io::{self, BufRead, Write};

use crate::error::GameError;
use crate::game::Direction;

/// User commands that can be issued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Move tiles in a direction
    Move(Direction),
    /// Quit the game
    Quit,
}

impl TryFrom<char> for Command {
    type Error = GameError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c.to_ascii_lowercase() {
            'w' => Ok(Command::Move(Direction::Up)),
            'a' => Ok(Command::Move(Direction::Left)),
            's' => Ok(Command::Move(Direction::Down)),
            'd' => Ok(Command::Move(Direction::Right)),
            'q' => Ok(Command::Quit),
            other => Err(GameError::InvalidInput(other)),
        }
    }
}

/// Reads a single command from stdin.
pub fn read_command() -> Result<Command, GameError> {
    print!("Move (w/a/s/d/q): ");
    io::stdout().flush()?;

    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line)?;

    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(GameError::EmptyInput);
    }

    let first_char = trimmed.chars().next().ok_or(GameError::EmptyInput)?;
    Command::try_from(first_char)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wasd() {
        assert_eq!(Command::try_from('w'), Ok(Command::Move(Direction::Up)));
        assert_eq!(Command::try_from('a'), Ok(Command::Move(Direction::Left)));
        assert_eq!(Command::try_from('s'), Ok(Command::Move(Direction::Down)));
        assert_eq!(Command::try_from('d'), Ok(Command::Move(Direction::Right)));
    }

    #[test]
    fn test_parse_uppercase() {
        assert_eq!(Command::try_from('W'), Ok(Command::Move(Direction::Up)));
        assert_eq!(Command::try_from('A'), Ok(Command::Move(Direction::Left)));
        assert_eq!(Command::try_from('S'), Ok(Command::Move(Direction::Down)));
        assert_eq!(Command::try_from('D'), Ok(Command::Move(Direction::Right)));
    }

    #[test]
    fn test_parse_quit() {
        assert_eq!(Command::try_from('q'), Ok(Command::Quit));
        assert_eq!(Command::try_from('Q'), Ok(Command::Quit));
    }

    #[test]
    fn test_invalid_input() {
        assert!(matches!(
            Command::try_from('x'),
            Err(GameError::InvalidInput('x'))
        ));
        assert!(matches!(
            Command::try_from('1'),
            Err(GameError::InvalidInput('1'))
        ));
        assert!(matches!(
            Command::try_from(' '),
            Err(GameError::InvalidInput(' '))
        ));
    }

    #[test]
    fn test_command_clone() {
        let cmd = Command::Move(Direction::Up);
        let cloned = cmd.clone();
        assert_eq!(cmd, cloned);
    }

    #[test]
    fn test_command_debug() {
        assert_eq!(format!("{:?}", Command::Move(Direction::Up)), "Move(Up)");
        assert_eq!(format!("{:?}", Command::Quit), "Quit");
    }
}
