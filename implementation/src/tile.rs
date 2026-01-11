use crate::error::{GameError, GameResult};

/// Represents a single tile value
/// 0 represents an empty cell, other values must be powers of 2
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile(u32);

impl Tile {
    pub const EMPTY: Tile = Tile(0);

    /// Creates a new tile with the given value
    /// Returns error if value is not 0 or a power of 2
    pub fn new(value: u32) -> GameResult<Self> {
        if value == 0 || value.is_power_of_two() {
            Ok(Tile(value))
        } else {
            Err(GameError::InvalidTileValue(value))
        }
    }

    /// Returns the tile's value
    pub fn value(&self) -> u32 {
        self.0
    }

    /// Checks if the tile is empty
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }

    /// Checks if this tile can merge with another
    pub fn can_merge(&self, other: &Tile) -> bool {
        !self.is_empty() && self.0 == other.0
    }

    /// Merges this tile with another, returning the new tile
    /// Returns error if tiles cannot be merged
    pub fn merge(&self, other: &Tile) -> GameResult<Tile> {
        if self.can_merge(other) {
            Ok(Tile(self.0 + other.0))
        } else {
            Err(GameError::InvalidMerge {
                tile1: self.0,
                tile2: other.0,
            })
        }
    }
}

impl Default for Tile {
    fn default() -> Self {
        Tile::EMPTY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_tile() {
        let tile = Tile::EMPTY;
        assert_eq!(tile.value(), 0);
        assert!(tile.is_empty());
    }

    #[test]
    fn test_valid_tile_creation() {
        assert!(Tile::new(0).is_ok());
        assert!(Tile::new(2).is_ok());
        assert!(Tile::new(4).is_ok());
        assert!(Tile::new(2048).is_ok());
    }

    #[test]
    fn test_invalid_tile_creation() {
        assert!(Tile::new(3).is_err());
        assert!(Tile::new(5).is_err());
        assert!(Tile::new(100).is_err());
    }

    #[test]
    fn test_can_merge() {
        let tile1 = Tile::new(2).unwrap();
        let tile2 = Tile::new(2).unwrap();
        let tile3 = Tile::new(4).unwrap();
        let empty = Tile::EMPTY;

        assert!(tile1.can_merge(&tile2));
        assert!(!tile1.can_merge(&tile3));
        assert!(!tile1.can_merge(&empty));
        assert!(!empty.can_merge(&tile1));
    }

    #[test]
    fn test_merge_success() {
        let tile1 = Tile::new(2).unwrap();
        let tile2 = Tile::new(2).unwrap();
        let merged = tile1.merge(&tile2).unwrap();
        assert_eq!(merged.value(), 4);
    }

    #[test]
    fn test_merge_failure() {
        let tile1 = Tile::new(2).unwrap();
        let tile2 = Tile::new(4).unwrap();
        assert!(tile1.merge(&tile2).is_err());
    }

    #[test]
    fn test_default() {
        let tile: Tile = Default::default();
        assert_eq!(tile, Tile::EMPTY);
    }
}
