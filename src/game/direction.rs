/// Represents a movement direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Parse a character into a direction
    /// Supports case-insensitive: w/W for up, a/A for left, s/S for down, d/D for right
    pub fn from_char(c: char) -> Option<Direction> {
        match c.to_lowercase().next().unwrap_or('\0') {
            'w' => Some(Direction::Up),
            'a' => Some(Direction::Left),
            's' => Some(Direction::Down),
            'd' => Some(Direction::Right),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direction_from_char_lowercase() {
        assert_eq!(Direction::from_char('w'), Some(Direction::Up));
        assert_eq!(Direction::from_char('a'), Some(Direction::Left));
        assert_eq!(Direction::from_char('s'), Some(Direction::Down));
        assert_eq!(Direction::from_char('d'), Some(Direction::Right));
    }

    #[test]
    fn test_direction_from_char_uppercase() {
        assert_eq!(Direction::from_char('W'), Some(Direction::Up));
        assert_eq!(Direction::from_char('A'), Some(Direction::Left));
        assert_eq!(Direction::from_char('S'), Some(Direction::Down));
        assert_eq!(Direction::from_char('D'), Some(Direction::Right));
    }

    #[test]
    fn test_direction_from_char_invalid() {
        assert_eq!(Direction::from_char('x'), None);
        assert_eq!(Direction::from_char('q'), None);
        assert_eq!(Direction::from_char('1'), None);
    }

    #[test]
    fn test_direction_equality() {
        assert_eq!(Direction::Up, Direction::Up);
        assert_ne!(Direction::Up, Direction::Down);
    }
}
