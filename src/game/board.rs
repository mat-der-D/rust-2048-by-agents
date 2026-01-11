use std::fmt;

use rand::seq::SliceRandom;
use rand::Rng;

use super::direction::Direction;
use super::state::GameState;
use crate::error::GameError;

/// The game board containing tiles and score.
///
/// The board is represented as a 4x4 grid where:
/// - 0 represents an empty cell
/// - Non-zero values represent tile values (2, 4, 8, 16, etc.)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// 4x4 grid of tiles. tiles[row][col]
    tiles: [[u32; 4]; 4],
    /// Current score
    score: u32,
    /// Whether the player has reached 2048
    has_won: bool,
}

impl Board {
    /// Size of the board (4x4)
    pub const SIZE: usize = 4;
    /// Winning tile value
    pub const WIN_VALUE: u32 = 2048;

    /// Creates a new empty board.
    pub fn new() -> Self {
        Self {
            tiles: [[0; 4]; 4],
            score: 0,
            has_won: false,
        }
    }

    /// Returns the current score.
    pub fn score(&self) -> u32 {
        self.score
    }

    /// Returns the current game state.
    pub fn state(&self) -> GameState {
        if self.has_won {
            if self.has_valid_moves() {
                GameState::Won
            } else {
                GameState::GameOver
            }
        } else if self.has_valid_moves() {
            GameState::Playing
        } else {
            GameState::GameOver
        }
    }

    /// Performs a move in the specified direction.
    /// Returns Ok(()) if the move changed the board, Err(InvalidMove) otherwise.
    pub fn make_move(&mut self, direction: Direction) -> Result<(), GameError> {
        let (new_tiles, points, changed) = match direction {
            Direction::Left => self.slide_left(),
            Direction::Right => self.slide_right(),
            Direction::Up => self.slide_up(),
            Direction::Down => self.slide_down(),
        };

        if !changed {
            return Err(GameError::InvalidMove);
        }

        self.tiles = new_tiles;
        self.score += points;

        if !self.has_won && self.contains_value(Self::WIN_VALUE) {
            self.has_won = true;
        }

        self.spawn_random_tile();

        Ok(())
    }

    /// Spawns a random tile (90% chance of 2, 10% chance of 4) in an empty cell.
    pub fn spawn_random_tile(&mut self) {
        let empty_cells: Vec<(usize, usize)> = (0..4)
            .flat_map(|row| (0..4).map(move |col| (row, col)))
            .filter(|&(row, col)| self.tiles[row][col] == 0)
            .collect();

        if let Some(&(row, col)) = empty_cells.choose(&mut rand::thread_rng()) {
            let value = if rand::thread_rng().gen_bool(0.9) {
                2
            } else {
                4
            };
            self.tiles[row][col] = value;
        }
    }

    /// Checks if any valid moves remain.
    pub fn has_valid_moves(&self) -> bool {
        // Check for empty cells
        for row in 0..4 {
            for col in 0..4 {
                if self.tiles[row][col] == 0 {
                    return true;
                }
            }
        }

        // Check for adjacent matching tiles
        for row in 0..4 {
            for col in 0..4 {
                let value = self.tiles[row][col];
                // Check right neighbor
                if col < 3 && self.tiles[row][col + 1] == value {
                    return true;
                }
                // Check bottom neighbor
                if row < 3 && self.tiles[row + 1][col] == value {
                    return true;
                }
            }
        }

        false
    }

    /// Checks if the board contains the specified value.
    fn contains_value(&self, value: u32) -> bool {
        self.tiles
            .iter()
            .any(|row| row.iter().any(|&cell| cell == value))
    }

    /// Slides and merges a single row to the left.
    /// Returns (new_row, points_scored, changed).
    fn slide_row_left(row: [u32; 4]) -> ([u32; 4], u32, bool) {
        let mut result = [0u32; 4];
        let mut score = 0u32;
        let mut write_pos = 0;
        let mut last_merged_pos: Option<usize> = None;

        for read_pos in 0..4 {
            let value = row[read_pos];
            if value == 0 {
                continue;
            }

            // Check if we can merge with the last written tile
            if write_pos > 0
                && result[write_pos - 1] == value
                && last_merged_pos != Some(write_pos - 1)
            {
                // Merge: double the value
                result[write_pos - 1] *= 2;
                score += result[write_pos - 1];
                last_merged_pos = Some(write_pos - 1);
            } else {
                // No merge: place the tile
                result[write_pos] = value;
                write_pos += 1;
            }
        }

        let changed = result != row;
        (result, score, changed)
    }

    fn slide_left(&self) -> ([[u32; 4]; 4], u32, bool) {
        let mut new_tiles = [[0u32; 4]; 4];
        let mut total_score = 0;
        let mut changed = false;

        for row in 0..4 {
            let (new_row, points, row_changed) = Self::slide_row_left(self.tiles[row]);
            new_tiles[row] = new_row;
            total_score += points;
            changed = changed || row_changed;
        }

        (new_tiles, total_score, changed)
    }

    fn slide_right(&self) -> ([[u32; 4]; 4], u32, bool) {
        let mut new_tiles = [[0u32; 4]; 4];
        let mut total_score = 0;
        let mut changed = false;

        for row in 0..4 {
            let mut reversed = self.tiles[row];
            reversed.reverse();
            let (mut new_row, points, row_changed) = Self::slide_row_left(reversed);
            new_row.reverse();
            new_tiles[row] = new_row;
            total_score += points;
            changed = changed || row_changed;
        }

        (new_tiles, total_score, changed)
    }

    fn slide_up(&self) -> ([[u32; 4]; 4], u32, bool) {
        let mut new_tiles = [[0u32; 4]; 4];
        let mut total_score = 0;
        let mut changed = false;

        for col in 0..4 {
            let column: [u32; 4] = [
                self.tiles[0][col],
                self.tiles[1][col],
                self.tiles[2][col],
                self.tiles[3][col],
            ];
            let (new_col, points, col_changed) = Self::slide_row_left(column);
            for row in 0..4 {
                new_tiles[row][col] = new_col[row];
            }
            total_score += points;
            changed = changed || col_changed;
        }

        (new_tiles, total_score, changed)
    }

    fn slide_down(&self) -> ([[u32; 4]; 4], u32, bool) {
        let mut new_tiles = [[0u32; 4]; 4];
        let mut total_score = 0;
        let mut changed = false;

        for col in 0..4 {
            let column: [u32; 4] = [
                self.tiles[3][col],
                self.tiles[2][col],
                self.tiles[1][col],
                self.tiles[0][col],
            ];
            let (new_col, points, col_changed) = Self::slide_row_left(column);
            for row in 0..4 {
                new_tiles[3 - row][col] = new_col[row];
            }
            total_score += points;
            changed = changed || col_changed;
        }

        (new_tiles, total_score, changed)
    }
}

impl Default for Board {
    /// Creates a new board with two random tiles.
    fn default() -> Self {
        let mut board = Self::new();
        board.spawn_random_tile();
        board.spawn_random_tile();
        board
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let separator = "+------+------+------+------+";

        for row in &self.tiles {
            writeln!(f, "{}", separator)?;
            write!(f, "|")?;
            for &tile in row {
                if tile == 0 {
                    write!(f, "      |")?;
                } else {
                    write!(f, "{:^6}|", tile)?;
                }
            }
            writeln!(f)?;
        }
        writeln!(f, "{}", separator)?;
        write!(f, "Score: {}", self.score)
    }
}

#[cfg(test)]
impl Board {
    /// Creates a board from a predefined tile array (for testing).
    pub fn from_tiles(tiles: [[u32; 4]; 4]) -> Self {
        let has_won = tiles
            .iter()
            .any(|row| row.iter().any(|&cell| cell >= Self::WIN_VALUE));
        Self {
            tiles,
            score: 0,
            has_won,
        }
    }

    /// Makes a move without spawning a new tile (for deterministic testing).
    pub fn make_move_without_spawn(&mut self, direction: Direction) -> bool {
        let (new_tiles, points, changed) = match direction {
            Direction::Left => self.slide_left(),
            Direction::Right => self.slide_right(),
            Direction::Up => self.slide_up(),
            Direction::Down => self.slide_down(),
        };

        if changed {
            self.tiles = new_tiles;
            self.score += points;
            if !self.has_won && self.contains_value(Self::WIN_VALUE) {
                self.has_won = true;
            }
        }
        changed
    }

    /// Returns a reference to the tiles (for testing).
    pub fn tiles(&self) -> &[[u32; 4]; 4] {
        &self.tiles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // === Slide Row Left Tests ===

    #[test]
    fn test_slide_row_left_empty() {
        let row = [0, 0, 0, 0];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [0, 0, 0, 0]);
        assert_eq!(score, 0);
        assert!(!changed);
    }

    #[test]
    fn test_slide_row_left_single_tile() {
        let row = [0, 0, 2, 0];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [2, 0, 0, 0]);
        assert_eq!(score, 0);
        assert!(changed);
    }

    #[test]
    fn test_slide_row_left_no_merge() {
        let row = [2, 4, 8, 16];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [2, 4, 8, 16]);
        assert_eq!(score, 0);
        assert!(!changed);
    }

    #[test]
    fn test_slide_row_left_simple_merge() {
        let row = [2, 2, 0, 0];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [4, 0, 0, 0]);
        assert_eq!(score, 4);
        assert!(changed);
    }

    #[test]
    fn test_slide_row_left_double_merge() {
        let row = [2, 2, 4, 4];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [4, 8, 0, 0]);
        assert_eq!(score, 12);
        assert!(changed);
    }

    #[test]
    fn test_slide_row_left_no_chain_merge() {
        // [2, 2, 2, 2] should become [4, 4, 0, 0], not [8, 0, 0, 0]
        let row = [2, 2, 2, 2];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [4, 4, 0, 0]);
        assert_eq!(score, 8);
        assert!(changed);
    }

    #[test]
    fn test_slide_row_left_merge_with_gap() {
        let row = [2, 0, 0, 2];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [4, 0, 0, 0]);
        assert_eq!(score, 4);
        assert!(changed);
    }

    #[test]
    fn test_slide_row_left_three_same() {
        // [2, 2, 2, 0] should become [4, 2, 0, 0]
        let row = [2, 2, 2, 0];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [4, 2, 0, 0]);
        assert_eq!(score, 4);
        assert!(changed);
    }

    #[test]
    fn test_slide_row_left_already_left() {
        let row = [2, 0, 0, 0];
        let (result, score, changed) = Board::slide_row_left(row);
        assert_eq!(result, [2, 0, 0, 0]);
        assert_eq!(score, 0);
        assert!(!changed);
    }

    // === Direction Tests ===

    #[test]
    fn test_slide_left() {
        let mut board = Board::from_tiles([
            [0, 2, 2, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Left);
        assert_eq!(board.tiles()[0], [4, 0, 0, 0]);
        assert_eq!(board.score(), 4);
    }

    #[test]
    fn test_slide_right() {
        let mut board = Board::from_tiles([
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Right);
        assert_eq!(board.tiles()[0], [0, 0, 0, 4]);
        assert_eq!(board.score(), 4);
    }

    #[test]
    fn test_slide_up() {
        let mut board = Board::from_tiles([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Up);
        assert_eq!(board.tiles()[0][0], 4);
        assert_eq!(board.tiles()[1][0], 0);
        assert_eq!(board.score(), 4);
    }

    #[test]
    fn test_slide_down() {
        let mut board = Board::from_tiles([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Down);
        assert_eq!(board.tiles()[3][0], 4);
        assert_eq!(board.tiles()[0][0], 0);
        assert_eq!(board.score(), 4);
    }

    #[test]
    fn test_slide_up_multiple_columns() {
        let mut board = Board::from_tiles([
            [2, 4, 0, 8],
            [2, 4, 0, 8],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Up);
        assert_eq!(board.tiles()[0], [4, 8, 0, 16]);
        assert_eq!(board.tiles()[1], [0, 0, 0, 0]);
        assert_eq!(board.score(), 28);
    }

    #[test]
    fn test_slide_down_multiple_columns() {
        let mut board = Board::from_tiles([
            [2, 4, 0, 8],
            [2, 4, 0, 8],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Down);
        assert_eq!(board.tiles()[3], [4, 8, 0, 16]);
        assert_eq!(board.tiles()[0], [0, 0, 0, 0]);
        assert_eq!(board.score(), 28);
    }

    // === Game Over Tests ===

    #[test]
    fn test_game_over_full_board_no_merges() {
        let board = Board::from_tiles([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        assert_eq!(board.state(), GameState::GameOver);
    }

    #[test]
    fn test_not_game_over_with_empty_cell() {
        let board = Board::from_tiles([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 0],
        ]);
        assert_eq!(board.state(), GameState::Playing);
    }

    #[test]
    fn test_not_game_over_with_horizontal_merge() {
        let board = Board::from_tiles([
            [2, 2, 4, 8],
            [4, 8, 16, 32],
            [8, 16, 32, 64],
            [16, 32, 64, 128],
        ]);
        assert_eq!(board.state(), GameState::Playing);
    }

    #[test]
    fn test_not_game_over_with_vertical_merge() {
        let board = Board::from_tiles([
            [2, 4, 8, 16],
            [2, 8, 16, 32],
            [4, 16, 32, 64],
            [8, 32, 64, 128],
        ]);
        assert_eq!(board.state(), GameState::Playing);
    }

    // === Win Tests ===

    #[test]
    fn test_win_condition_reached() {
        let mut board = Board::from_tiles([
            [1024, 1024, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        // Reset has_won since from_tiles sets it automatically
        board.has_won = false;
        board.make_move_without_spawn(Direction::Left);
        assert_eq!(board.state(), GameState::Won);
        assert_eq!(board.tiles()[0][0], 2048);
    }

    #[test]
    fn test_can_continue_after_win() {
        let board = Board::from_tiles([
            [2048, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        assert_eq!(board.state(), GameState::Won);
        assert!(board.has_valid_moves());
    }

    #[test]
    fn test_win_and_game_over() {
        let board = Board::from_tiles([
            [2048, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        assert_eq!(board.state(), GameState::GameOver);
    }

    // === Score Tests ===

    #[test]
    fn test_score_from_merge() {
        let mut board = Board::from_tiles([
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Left);
        assert_eq!(board.score(), 4);
    }

    #[test]
    fn test_score_accumulates() {
        let mut board = Board::from_tiles([
            [2, 2, 4, 4],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Left);
        assert_eq!(board.score(), 12); // 4 + 8
    }

    #[test]
    fn test_score_accumulates_multiple_moves() {
        let mut board = Board::from_tiles([
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        board.make_move_without_spawn(Direction::Left); // 4 points
        assert_eq!(board.score(), 4);

        board.tiles[0][1] = 4;
        board.make_move_without_spawn(Direction::Left); // 8 points
        assert_eq!(board.score(), 12);
    }

    // === Invalid Move Tests ===

    #[test]
    fn test_invalid_move_no_change() {
        let mut board = Board::from_tiles([
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let result = board.make_move_without_spawn(Direction::Left);
        assert!(!result);
    }

    #[test]
    fn test_invalid_move_full_row() {
        let mut board = Board::from_tiles([
            [2, 4, 8, 16],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let result = board.make_move_without_spawn(Direction::Left);
        assert!(!result);
    }

    // === Default Tests ===

    #[test]
    fn test_default_creates_two_tiles() {
        let board = Board::default();
        let tile_count: usize = board
            .tiles
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&tile| tile > 0)
            .count();
        assert_eq!(tile_count, 2);
    }

    #[test]
    fn test_default_tiles_are_2_or_4() {
        let board = Board::default();
        for row in &board.tiles {
            for &tile in row {
                if tile > 0 {
                    assert!(tile == 2 || tile == 4);
                }
            }
        }
    }

    // === Display Tests ===

    #[test]
    fn test_display_format() {
        let board = Board::from_tiles([
            [2, 0, 0, 0],
            [0, 4, 0, 0],
            [0, 0, 8, 0],
            [0, 0, 0, 16],
        ]);
        let display = format!("{}", board);
        assert!(display.contains("2"));
        assert!(display.contains("4"));
        assert!(display.contains("8"));
        assert!(display.contains("16"));
        assert!(display.contains("Score: 0"));
    }

    #[test]
    fn test_display_large_numbers() {
        let board = Board::from_tiles([
            [2048, 4096, 8192, 16384],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let display = format!("{}", board);
        assert!(display.contains("2048"));
        assert!(display.contains("4096"));
        assert!(display.contains("8192"));
        assert!(display.contains("16384"));
    }
}
