/// Represents the four movement directions in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Returns all possible directions for iteration.
    pub fn all() -> [Direction; 4] {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direction_all() {
        let all = Direction::all();
        assert_eq!(all.len(), 4);
        assert!(all.contains(&Direction::Up));
        assert!(all.contains(&Direction::Down));
        assert!(all.contains(&Direction::Left));
        assert!(all.contains(&Direction::Right));
    }

    #[test]
    fn test_direction_clone() {
        let dir = Direction::Up;
        let cloned = dir.clone();
        assert_eq!(dir, cloned);
    }

    #[test]
    fn test_direction_debug() {
        assert_eq!(format!("{:?}", Direction::Up), "Up");
        assert_eq!(format!("{:?}", Direction::Down), "Down");
        assert_eq!(format!("{:?}", Direction::Left), "Left");
        assert_eq!(format!("{:?}", Direction::Right), "Right");
    }
}
