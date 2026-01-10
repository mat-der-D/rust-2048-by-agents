/// Represents a single tile value on the board
/// Valid values are powers of 2: 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, ...
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile(pub u32);

impl Tile {
    /// Create a new tile with validation that value is a power of 2
    pub fn new(value: u32) -> Option<Tile> {
        // Validate power of 2: a power of 2 has only one bit set
        // x & (x - 1) == 0 when x is a power of 2
        if value > 0 && (value & (value - 1)) == 0 {
            Some(Tile(value))
        } else {
            None
        }
    }

    /// Get the numeric value of this tile
    pub fn value(&self) -> u32 {
        self.0
    }

    /// Merge two identical tiles into one of double value
    pub fn merge(self, other: Self) -> Option<Tile> {
        if self == other {
            Tile::new(self.0 * 2)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_new_valid_powers_of_two() {
        assert_eq!(Tile::new(2), Some(Tile(2)));
        assert_eq!(Tile::new(4), Some(Tile(4)));
        assert_eq!(Tile::new(8), Some(Tile(8)));
        assert_eq!(Tile::new(2048), Some(Tile(2048)));
    }

    #[test]
    fn test_tile_new_invalid_values() {
        assert_eq!(Tile::new(0), None);
        assert_eq!(Tile::new(3), None);
        assert_eq!(Tile::new(5), None);
        assert_eq!(Tile::new(7), None);
    }

    #[test]
    fn test_tile_value() {
        let tile = Tile::new(16).unwrap();
        assert_eq!(tile.value(), 16);
    }

    #[test]
    fn test_tile_merge_identical() {
        let t1 = Tile::new(2).unwrap();
        let t2 = Tile::new(2).unwrap();
        assert_eq!(t1.merge(t2), Some(Tile(4)));
    }

    #[test]
    fn test_tile_merge_different() {
        let t1 = Tile::new(2).unwrap();
        let t2 = Tile::new(4).unwrap();
        assert_eq!(t1.merge(t2), None);
    }

    #[test]
    fn test_tile_merge_chain() {
        let t1 = Tile::new(2).unwrap();
        let t2 = Tile::new(2).unwrap();
        let merged = t1.merge(t2).unwrap();
        assert_eq!(merged.value(), 4);
    }

    #[test]
    fn test_tile_equality() {
        assert_eq!(Tile(2), Tile(2));
        assert_ne!(Tile(2), Tile(4));
    }

    #[test]
    fn test_tile_ordering() {
        assert!(Tile(2) < Tile(4));
        assert!(Tile(8) > Tile(4));
    }
}
