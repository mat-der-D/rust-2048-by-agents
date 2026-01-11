use crate::error::{GameError, GameResult};
use crate::rng::TileSpawner;
use crate::tile::Tile;

/// 4x4 game board
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    cells: [[Tile; 4]; 4],
}

impl Board {
    /// Creates a new empty board
    pub fn new() -> Self {
        Self {
            cells: [[Tile::EMPTY; 4]; 4],
        }
    }

    /// Creates a board from a 2D array of values (for testing)
    pub fn from_values(values: [[u32; 4]; 4]) -> GameResult<Self> {
        let mut cells = [[Tile::EMPTY; 4]; 4];
        for row in 0..4 {
            for col in 0..4 {
                cells[row][col] = Tile::new(values[row][col])?;
            }
        }
        Ok(Self { cells })
    }

    /// Gets the tile at the specified position
    pub fn get(&self, row: usize, col: usize) -> Option<Tile> {
        if row < 4 && col < 4 {
            Some(self.cells[row][col])
        } else {
            None
        }
    }

    /// Sets the tile at the specified position
    pub fn set(&mut self, row: usize, col: usize, tile: Tile) -> GameResult<()> {
        if row < 4 && col < 4 {
            self.cells[row][col] = tile;
            Ok(())
        } else {
            Err(GameError::OutOfBounds { row, col })
        }
    }

    /// Returns a list of empty cell positions
    pub fn empty_cells(&self) -> Vec<(usize, usize)> {
        let mut empty = Vec::new();
        for row in 0..4 {
            for col in 0..4 {
                if self.cells[row][col].is_empty() {
                    empty.push((row, col));
                }
            }
        }
        empty
    }

    /// Checks if there are any valid moves available
    pub fn has_valid_moves(&self) -> bool {
        // Check for empty cells
        if !self.empty_cells().is_empty() {
            return true;
        }

        // Check for possible merges horizontally
        for row in 0..4 {
            for col in 0..3 {
                if self.cells[row][col].can_merge(&self.cells[row][col + 1]) {
                    return true;
                }
            }
        }

        // Check for possible merges vertically
        for row in 0..3 {
            for col in 0..4 {
                if self.cells[row][col].can_merge(&self.cells[row + 1][col]) {
                    return true;
                }
            }
        }

        false
    }

    /// Returns the maximum tile value on the board
    pub fn max_tile(&self) -> u32 {
        let mut max = 0;
        for row in 0..4 {
            for col in 0..4 {
                let value = self.cells[row][col].value();
                if value > max {
                    max = value;
                }
            }
        }
        max
    }

    /// Spawns a random tile in an empty cell
    pub fn spawn_random_tile(&mut self, spawner: &mut dyn TileSpawner) -> GameResult<()> {
        let empty = self.empty_cells();
        if empty.is_empty() {
            return Err(GameError::NoEmptyCells);
        }

        let index = spawner.random_index(empty.len());
        let (row, col) = empty[index];
        let value = spawner.random_tile_value();
        self.cells[row][col] = Tile::new(value)?;
        Ok(())
    }

    /// Slides and merges a single line of tiles to the left
    /// Returns (changed, score_gained)
    ///
    /// Algorithm:
    /// 1. Collect all non-empty tiles
    /// 2. Merge adjacent equal tiles (left to right, no double merges)
    /// 3. Fill remaining positions with empty tiles
    fn slide_line(line: &mut [Tile; 4]) -> (bool, u32) {
        let original = *line;
        let mut score = 0;

        // Collect non-empty tiles
        let mut tiles: Vec<Tile> = line.iter().filter(|t| !t.is_empty()).copied().collect();

        // Merge adjacent equal tiles
        let mut i = 0;
        while i < tiles.len() {
            if i + 1 < tiles.len() && tiles[i].can_merge(&tiles[i + 1]) {
                // Safe to unwrap because can_merge() guarantees merge will succeed
                let merged = tiles[i]
                    .merge(&tiles[i + 1])
                    .expect("merge should succeed after can_merge check");
                score += merged.value();
                tiles[i] = merged;
                tiles.remove(i + 1);
            }
            i += 1;
        }

        // Fill line with merged tiles and empties
        for i in 0..4 {
            line[i] = if i < tiles.len() {
                tiles[i]
            } else {
                Tile::EMPTY
            };
        }

        (original != *line, score)
    }

    /// Slides tiles left
    pub fn slide_left(&mut self) -> GameResult<(bool, u32)> {
        let mut changed = false;
        let mut total_score = 0;

        for row in 0..4 {
            let (row_changed, score) = Self::slide_line(&mut self.cells[row]);
            changed = changed || row_changed;
            total_score += score;
        }

        Ok((changed, total_score))
    }

    /// Slides tiles right
    pub fn slide_right(&mut self) -> GameResult<(bool, u32)> {
        let mut changed = false;
        let mut total_score = 0;

        for row in 0..4 {
            // Reverse, slide, reverse back
            self.cells[row].reverse();
            let (row_changed, score) = Self::slide_line(&mut self.cells[row]);
            self.cells[row].reverse();
            changed = changed || row_changed;
            total_score += score;
        }

        Ok((changed, total_score))
    }

    /// Slides tiles up
    pub fn slide_up(&mut self) -> GameResult<(bool, u32)> {
        let mut changed = false;
        let mut total_score = 0;

        for col in 0..4 {
            // Extract column
            let mut column = [
                self.cells[0][col],
                self.cells[1][col],
                self.cells[2][col],
                self.cells[3][col],
            ];

            let (col_changed, score) = Self::slide_line(&mut column);

            // Put column back
            for row in 0..4 {
                self.cells[row][col] = column[row];
            }

            changed = changed || col_changed;
            total_score += score;
        }

        Ok((changed, total_score))
    }

    /// Slides tiles down
    pub fn slide_down(&mut self) -> GameResult<(bool, u32)> {
        let mut changed = false;
        let mut total_score = 0;

        for col in 0..4 {
            // Extract column
            let mut column = [
                self.cells[0][col],
                self.cells[1][col],
                self.cells[2][col],
                self.cells[3][col],
            ];

            // Reverse, slide, reverse back
            column.reverse();
            let (col_changed, score) = Self::slide_line(&mut column);
            column.reverse();

            // Put column back
            for row in 0..4 {
                self.cells[row][col] = column[row];
            }

            changed = changed || col_changed;
            total_score += score;
        }

        Ok((changed, total_score))
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::DeterministicSpawner;

    #[test]
    fn test_new_board() {
        let board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);
        assert_eq!(board.max_tile(), 0);
    }

    #[test]
    fn test_from_values() {
        let values = [[2, 0, 0, 0], [0, 4, 0, 0], [0, 0, 8, 0], [0, 0, 0, 16]];
        let board = Board::from_values(values).unwrap();
        assert_eq!(board.get(0, 0).unwrap().value(), 2);
        assert_eq!(board.get(1, 1).unwrap().value(), 4);
        assert_eq!(board.max_tile(), 16);
    }

    #[test]
    fn test_get_set() {
        let mut board = Board::new();
        let tile = Tile::new(2).unwrap();
        board.set(0, 0, tile).unwrap();
        assert_eq!(board.get(0, 0).unwrap(), tile);
        assert!(board.get(5, 5).is_none());
        assert!(board.set(5, 5, tile).is_err());
    }

    #[test]
    fn test_empty_cells() {
        let mut board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);

        board.set(0, 0, Tile::new(2).unwrap()).unwrap();
        assert_eq!(board.empty_cells().len(), 15);
    }

    #[test]
    fn test_spawn_random_tile() {
        let mut board = Board::new();
        let mut spawner = DeterministicSpawner::new(vec![2], vec![0]);
        board.spawn_random_tile(&mut spawner).unwrap();
        assert_eq!(board.empty_cells().len(), 15);
    }

    #[test]
    fn test_slide_left_simple() {
        let values = [[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_left().unwrap();
        assert!(!changed); // Already at left
        assert_eq!(score, 0);
    }

    #[test]
    fn test_slide_left_with_movement() {
        let values = [[0, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_left().unwrap();
        assert!(changed);
        assert_eq!(score, 0);
        assert_eq!(board.get(0, 0).unwrap().value(), 2);
        assert_eq!(board.get(0, 1).unwrap().value(), 0);
    }

    #[test]
    fn test_slide_left_with_merge() {
        let values = [[2, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_left().unwrap();
        assert!(changed);
        assert_eq!(score, 4);
        assert_eq!(board.get(0, 0).unwrap().value(), 4);
        assert_eq!(board.get(0, 1).unwrap().value(), 0);
    }

    #[test]
    fn test_slide_left_multiple_merges() {
        let values = [[2, 2, 4, 4], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_left().unwrap();
        assert!(changed);
        assert_eq!(score, 12); // 4 + 8
        assert_eq!(board.get(0, 0).unwrap().value(), 4);
        assert_eq!(board.get(0, 1).unwrap().value(), 8);
    }

    #[test]
    fn test_slide_right() {
        let values = [[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_right().unwrap();
        assert!(changed);
        assert_eq!(score, 0);
        assert_eq!(board.get(0, 3).unwrap().value(), 2);
        assert_eq!(board.get(0, 0).unwrap().value(), 0);
    }

    #[test]
    fn test_slide_up() {
        let values = [[0, 0, 0, 0], [2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_up().unwrap();
        assert!(changed);
        assert_eq!(score, 0);
        assert_eq!(board.get(0, 0).unwrap().value(), 2);
        assert_eq!(board.get(1, 0).unwrap().value(), 0);
    }

    #[test]
    fn test_slide_down() {
        let values = [[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]];
        let mut board = Board::from_values(values).unwrap();
        let (changed, score) = board.slide_down().unwrap();
        assert!(changed);
        assert_eq!(score, 0);
        assert_eq!(board.get(3, 0).unwrap().value(), 2);
        assert_eq!(board.get(0, 0).unwrap().value(), 0);
    }

    #[test]
    fn test_has_valid_moves_with_empty() {
        let values = [[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 0]];
        let board = Board::from_values(values).unwrap();
        assert!(board.has_valid_moves());
    }

    #[test]
    fn test_has_valid_moves_with_merge() {
        let values = [[2, 2, 4, 8], [4, 8, 16, 32], [8, 16, 32, 64], [16, 32, 64, 128]];
        let board = Board::from_values(values).unwrap();
        assert!(board.has_valid_moves());
    }

    #[test]
    fn test_no_valid_moves() {
        let values = [[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]];
        let board = Board::from_values(values).unwrap();
        assert!(!board.has_valid_moves());
    }

    #[test]
    fn test_max_tile() {
        let values = [[2, 4, 8, 16], [32, 64, 128, 256], [512, 1024, 2048, 4096], [0, 0, 0, 0]];
        let board = Board::from_values(values).unwrap();
        assert_eq!(board.max_tile(), 4096);
    }

    #[test]
    fn test_has_valid_moves_vertical_merge() {
        // Test board with only vertical merge possible
        let values = [[2, 4, 8, 16], [2, 8, 16, 32], [4, 16, 32, 64], [8, 32, 64, 128]];
        let board = Board::from_values(values).unwrap();
        assert!(board.has_valid_moves()); // First column has 2,2 that can merge
    }

    #[test]
    fn test_spawn_no_empty_cells() {
        let values = [[2, 4, 8, 16], [32, 64, 128, 256], [512, 1024, 2048, 4096], [2, 4, 8, 16]];
        let mut board = Board::from_values(values).unwrap();
        let mut spawner = DeterministicSpawner::new(vec![2], vec![0]);

        let result = board.spawn_random_tile(&mut spawner);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), crate::error::GameError::NoEmptyCells));
    }
}
