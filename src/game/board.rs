use crate::error::{GameError, Result};
use crate::game::tile::Tile;
use crate::game::direction::Direction;

/// 4x4 game board storing tiles
/// Uses a 1D array for cache-friendly access
/// Index calculation: row * 4 + col for position (row, col)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// Tiles on the board: 16 cells for 4x4 grid
    /// None represents empty cell, Some(Tile) represents occupied cell
    pub tiles: [Option<Tile>; 16],
}

impl Board {
    /// Create an empty board
    pub fn new() -> Self {
        Board { tiles: [None; 16] }
    }

    /// Get tile at (row, col)
    pub fn get(&self, row: usize, col: usize) -> Option<Tile> {
        if row >= 4 || col >= 4 {
            None
        } else {
            self.tiles[row * 4 + col]
        }
    }

    /// Set tile at (row, col) - PRIVATE: only called internally
    fn set(&mut self, row: usize, col: usize, tile: Option<Tile>) {
        if row < 4 && col < 4 {
            self.tiles[row * 4 + col] = tile;
        }
    }

    /// PUBLIC: Add a tile at a specific position (used for random tile placement)
    pub fn add_tile(&mut self, row: usize, col: usize, tile: Tile) -> Result<()> {
        if row >= 4 || col >= 4 {
            return Err(GameError::InvalidBoardState {
                reason: format!("Position ({}, {}) out of bounds", row, col),
            });
        }
        if self.tiles[row * 4 + col].is_some() {
            return Err(GameError::InvalidBoardState {
                reason: format!("Cell ({}, {}) already occupied", row, col),
            });
        }
        self.set(row, col, Some(tile));
        Ok(())
    }

    /// Get all empty cells as (row, col) tuples
    pub fn empty_cells(&self) -> Vec<(usize, usize)> {
        self.tiles
            .iter()
            .enumerate()
            .filter_map(|(idx, &tile)| {
                if tile.is_none() {
                    let row = idx / 4;
                    let col = idx % 4;
                    Some((row, col))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Slide tiles in a direction and merge
    /// Returns tuple (bool, Vec<u32>)
    /// - bool: true if board changed (move was valid)
    /// - Vec<u32>: values of merged tiles (e.g., [4, 8] if two merges occurred)
    pub fn slide(&mut self, direction: Direction) -> (bool, Vec<u32>) {
        let original = self.clone();
        let merged_values = self.perform_slide(direction);
        let changed = self != &original;
        (changed, merged_values)
    }

    fn perform_slide(&mut self, direction: Direction) -> Vec<u32> {
        match direction {
            Direction::Left => self.slide_left(),
            Direction::Right => self.slide_right(),
            Direction::Up => self.slide_up(),
            Direction::Down => self.slide_down(),
        }
    }

    /// Helper: Compress a row by removing None values
    fn compress_row(row: [Option<Tile>; 4]) -> [Option<Tile>; 4] {
        let tiles: Vec<Tile> = row.iter().filter_map(|&t| t).collect();

        let mut result = [None; 4];
        for (i, &tile) in tiles.iter().enumerate() {
            result[i] = Some(tile);
        }
        result
    }

    /// Merge adjacent identical tiles in a row
    /// Returns (merged_row, Vec of merged values for score tracking)
    fn merge_row(row: [Option<Tile>; 4]) -> ([Option<Tile>; 4], Vec<u32>) {
        let mut result = row;
        let mut merged_values = Vec::new();
        let mut i = 0;

        while i < 3 {
            match (result[i], result[i + 1]) {
                (Some(tile1), Some(tile2)) if tile1 == tile2 => {
                    if let Some(merged_tile) = tile1.merge(tile2) {
                        let value = merged_tile.value();
                        result[i] = Some(merged_tile);
                        result[i + 1] = None;
                        merged_values.push(value);
                        i += 2; // Skip next position to avoid double merging
                    } else {
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }

        (result, merged_values)
    }

    /// Slide left: compress → merge → compress
    pub fn slide_left(&mut self) -> Vec<u32> {
        let mut all_merged_values = Vec::new();

        for row in 0..4 {
            let row_tiles: [Option<Tile>; 4] = [
                self.get(row, 0),
                self.get(row, 1),
                self.get(row, 2),
                self.get(row, 3),
            ];

            let compressed = Self::compress_row(row_tiles);
            let (merged, mut values) = Self::merge_row(compressed);
            let final_row = Self::compress_row(merged);

            all_merged_values.append(&mut values);

            for col in 0..4 {
                self.set(row, col, final_row[col]);
            }
        }

        all_merged_values
    }

    /// Slide right: mirror of slide_left
    pub fn slide_right(&mut self) -> Vec<u32> {
        let mut all_merged_values = Vec::new();

        for row in 0..4 {
            let row_tiles: [Option<Tile>; 4] = [
                self.get(row, 3),
                self.get(row, 2),
                self.get(row, 1),
                self.get(row, 0),
            ];

            let compressed = Self::compress_row(row_tiles);
            let (merged, mut values) = Self::merge_row(compressed);
            let final_row = Self::compress_row(merged);

            all_merged_values.append(&mut values);

            for col in 0..4 {
                self.set(row, 3 - col, final_row[col]);
            }
        }

        all_merged_values
    }

    /// Slide up: transpose, slide left, transpose back
    pub fn slide_up(&mut self) -> Vec<u32> {
        self.transpose();
        let values = self.slide_left();
        self.transpose();
        values
    }

    /// Slide down: transpose, slide right, transpose back
    pub fn slide_down(&mut self) -> Vec<u32> {
        self.transpose();
        let values = self.slide_right();
        self.transpose();
        values
    }

    /// Transpose the board (swap rows and columns)
    pub fn transpose(&mut self) {
        let mut new_board = [None; 16];
        for row in 0..4 {
            for col in 0..4 {
                new_board[col * 4 + row] = self.tiles[row * 4 + col];
            }
        }
        self.tiles = new_board;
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

    #[test]
    fn test_board_new() {
        let board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);
    }

    #[test]
    fn test_board_get_empty() {
        let board = Board::new();
        assert_eq!(board.get(0, 0), None);
        assert_eq!(board.get(3, 3), None);
    }

    #[test]
    fn test_board_get_out_of_bounds() {
        let board = Board::new();
        assert_eq!(board.get(4, 0), None);
        assert_eq!(board.get(0, 4), None);
    }

    #[test]
    fn test_board_add_tile() {
        let mut board = Board::new();
        let tile = Tile::new(2).unwrap();
        assert!(board.add_tile(0, 0, tile).is_ok());
        assert_eq!(board.get(0, 0), Some(tile));
    }

    #[test]
    fn test_board_add_tile_out_of_bounds() {
        let mut board = Board::new();
        let tile = Tile::new(2).unwrap();
        assert!(board.add_tile(4, 0, tile).is_err());
        assert!(board.add_tile(0, 4, tile).is_err());
    }

    #[test]
    fn test_board_add_tile_occupied() {
        let mut board = Board::new();
        let tile1 = Tile::new(2).unwrap();
        let tile2 = Tile::new(4).unwrap();
        board.add_tile(0, 0, tile1).unwrap();
        assert!(board.add_tile(0, 0, tile2).is_err());
    }

    #[test]
    fn test_empty_cells() {
        let mut board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);

        board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();
        assert_eq!(board.empty_cells().len(), 15);

        board.add_tile(1, 1, Tile::new(4).unwrap()).unwrap();
        assert_eq!(board.empty_cells().len(), 14);
    }

    #[test]
    fn test_slide_left_basic() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();
        board.add_tile(0, 3, Tile::new(2).unwrap()).unwrap();

        let (changed, merged) = board.slide(Direction::Left);
        assert!(changed);
        assert_eq!(merged, vec![4]);
        assert_eq!(board.get(0, 0), Some(Tile::new(4).unwrap()));
    }

    #[test]
    fn test_slide_left_no_change() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();

        let (changed, merged) = board.slide(Direction::Left);
        assert!(!changed);
        assert_eq!(merged.len(), 0);
    }

    #[test]
    fn test_multiple_merges() {
        let mut board = Board::new();
        for col in 0..4 {
            board.add_tile(0, col, Tile::new(2).unwrap()).unwrap();
        }

        let (_, merged) = board.slide(Direction::Left);
        assert_eq!(merged.len(), 2);
        assert!(merged.contains(&4));
    }

    #[test]
    fn test_merge_prevents_double_merge() {
        let mut board = Board::new();
        for col in 0..4 {
            board.add_tile(0, col, Tile::new(2).unwrap()).unwrap();
        }

        board.slide(Direction::Left);

        assert_eq!(board.get(0, 0), Some(Tile::new(4).unwrap()));
        assert_eq!(board.get(0, 1), Some(Tile::new(4).unwrap()));
        assert_eq!(board.get(0, 2), None);
        assert_eq!(board.get(0, 3), None);
    }

    #[test]
    fn test_slide_right() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();
        board.add_tile(0, 1, Tile::new(2).unwrap()).unwrap();

        let (changed, merged) = board.slide(Direction::Right);
        assert!(changed);
        assert_eq!(merged, vec![4]);
        assert_eq!(board.get(0, 3), Some(Tile::new(4).unwrap()));
    }

    #[test]
    fn test_transpose() {
        let mut board = Board::new();
        board.add_tile(0, 1, Tile::new(2).unwrap()).unwrap();
        board.add_tile(2, 3, Tile::new(4).unwrap()).unwrap();

        board.transpose();

        assert_eq!(board.get(1, 0), Some(Tile::new(2).unwrap()));
        assert_eq!(board.get(3, 2), Some(Tile::new(4).unwrap()));
    }

    #[test]
    fn test_slide_up() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();
        board.add_tile(1, 0, Tile::new(2).unwrap()).unwrap();

        let (changed, merged) = board.slide(Direction::Up);
        assert!(changed);
        assert_eq!(merged, vec![4]);
        assert_eq!(board.get(0, 0), Some(Tile::new(4).unwrap()));
    }

    #[test]
    fn test_slide_down() {
        let mut board = Board::new();
        board.add_tile(2, 0, Tile::new(2).unwrap()).unwrap();
        board.add_tile(3, 0, Tile::new(2).unwrap()).unwrap();

        let (changed, merged) = board.slide(Direction::Down);
        assert!(changed);
        assert_eq!(merged, vec![4]);
        assert_eq!(board.get(3, 0), Some(Tile::new(4).unwrap()));
    }

    #[test]
    fn test_complex_merge_pattern() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();
        board.add_tile(0, 1, Tile::new(2).unwrap()).unwrap();
        board.add_tile(0, 2, Tile::new(4).unwrap()).unwrap();
        board.add_tile(0, 3, Tile::new(4).unwrap()).unwrap();

        let (_, merged) = board.slide(Direction::Left);
        let score: u32 = merged.iter().sum();
        assert_eq!(score, 12); // 4 + 8
    }
}
