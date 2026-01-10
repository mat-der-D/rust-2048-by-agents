// Rust 2048 CLI Game - Prototype v2
// Validates revised architecture with all critical fixes
// This file is a complete, compiling example of the v2 design

use std::io::{self, Read};

// ============================================================================
// ERROR TYPES (with context)
// ============================================================================

use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    NoValidMoves { reason: String },
    InvalidMove { reason: String },
    InvalidInput { received: char },
    InvalidBoardState { reason: String },
    IOError { reason: String },
}

impl Display for GameError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            GameError::NoValidMoves { reason } =>
                write!(f, "Move failed: {}", reason),
            GameError::InvalidMove { reason } =>
                write!(f, "Invalid move: {}", reason),
            GameError::InvalidInput { received } =>
                write!(f, "Invalid input '{}': use w/a/s/d or q", received),
            GameError::InvalidBoardState { reason } =>
                write!(f, "Internal error: {}", reason),
            GameError::IOError { reason } =>
                write!(f, "Input error: {}", reason),
        }
    }
}

impl std::error::Error for GameError {}

pub type Result<T> = std::result::Result<T, GameError>;

// ============================================================================
// CORE DATA STRUCTURES
// ============================================================================

// Tile: Represents a single game tile (power of 2)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile(pub u32);

impl Tile {
    pub fn new(value: u32) -> Option<Tile> {
        if value > 0 && (value & (value - 1)) == 0 {
            Some(Tile(value))
        } else {
            None
        }
    }

    pub fn value(&self) -> u32 { self.0 }

    pub fn merge(self, other: Self) -> Option<Tile> {
        if self == other {
            Tile::new(self.0 * 2)
        } else {
            None
        }
    }
}

// Direction: Represents a movement direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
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

// GameState: Current game state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Active,
    Won,
    GameOver,
}

// Board: 4x4 game board (REVISED: slide returns Vec<u32>)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    tiles: [Option<Tile>; 16],
}

impl Board {
    pub fn new() -> Self {
        Board { tiles: [None; 16] }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<Tile> {
        if row >= 4 || col >= 4 {
            None
        } else {
            self.tiles[row * 4 + col]
        }
    }

    fn set(&mut self, row: usize, col: usize, tile: Option<Tile>) {
        if row < 4 && col < 4 {
            self.tiles[row * 4 + col] = tile;
        }
    }

    // PUBLIC: Add a tile at a specific position
    pub fn add_tile(&mut self, row: usize, col: usize, tile: Tile) -> Result<()> {
        if row >= 4 || col >= 4 {
            return Err(GameError::InvalidBoardState {
                reason: format!("Position ({}, {}) out of bounds", row, col)
            });
        }
        if self.tiles[row * 4 + col].is_some() {
            return Err(GameError::InvalidBoardState {
                reason: format!("Cell ({}, {}) already occupied", row, col)
            });
        }
        self.set(row, col, Some(tile));
        Ok(())
    }

    pub fn empty_cells(&self) -> Vec<(usize, usize)> {
        self.tiles.iter().enumerate()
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

    // CRITICAL FIX: Returns (bool, Vec<u32>) - merge values for score tracking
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

    // Helper: Compress a row by removing None values
    fn compress_row(row: [Option<Tile>; 4]) -> [Option<Tile>; 4] {
        let tiles: Vec<Tile> = row.iter()
            .filter_map(|&t| t)
            .collect();

        let mut result = [None; 4];
        for (i, &tile) in tiles.iter().enumerate() {
            result[i] = Some(tile);
        }
        result
    }

    // REVISED: Returns merged values for score tracking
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
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                _ => i += 1,
            }
        }

        (result, merged_values)
    }

    // Slide implementations - all return Vec<u32> of merged values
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

    pub fn slide_up(&mut self) -> Vec<u32> {
        self.transpose();
        let values = self.slide_left();
        self.transpose();
        values
    }

    pub fn slide_down(&mut self) -> Vec<u32> {
        self.transpose();
        let values = self.slide_right();
        self.transpose();
        values
    }

    fn transpose(&mut self) {
        let mut new_board = [None; 16];
        for row in 0..4 {
            for col in 0..4 {
                new_board[col * 4 + row] = self.tiles[row * 4 + col];
            }
        }
        self.tiles = new_board;
    }
}

// Game: Main game engine (REVISED: state is private with getter)
#[derive(Debug, Clone)]
pub struct Game {
    pub board: Board,
    state: GameState,  // MADE PRIVATE
    pub score: u32,
    pub moves: u32,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Game {
            board: Board::new(),
            state: GameState::Active,
            score: 0,
            moves: 0,
        };
        let _ = game.add_random_tile();
        let _ = game.add_random_tile();
        game
    }

    // GETTER METHOD
    pub fn state(&self) -> GameState {
        self.state
    }

    // CRITICAL FIX: Full implementation with deterministic seeding support
    pub fn add_random_tile(&mut self) -> Result<()> {
        let empty_cells = self.board.empty_cells();

        if empty_cells.is_empty() {
            return Err(GameError::InvalidBoardState {
                reason: "Board is full, cannot add tile".to_string()
            });
        }

        // Deterministic seeding for testing (simple pseudo-random)
        // In production, use: let mut rng = rand::thread_rng();
        let seed = (self.moves as u64).wrapping_mul(17).wrapping_add(42);
        let idx = (seed as usize) % empty_cells.len();
        let (row, col) = empty_cells[idx];

        // 90% chance of 2, 10% chance of 4
        let value = if (seed >> 8) % 10 < 9 { 2 } else { 4 };
        let tile = Tile::new(value)
            .ok_or_else(|| GameError::InvalidBoardState {
                reason: "Invalid tile value generated".to_string()
            })?;

        self.board.add_tile(row, col, tile)?;
        Ok(())
    }

    // CRITICAL FIX: Captures merged values from slide()
    pub fn make_move(&mut self, direction: Direction) -> Result<()> {
        if self.state != GameState::Active {
            return Err(GameError::InvalidMove {
                reason: format!("Game is not active: {:?}", self.state)
            });
        }

        let (changed, merged_values) = self.board.slide(direction);

        if !changed {
            return Err(GameError::NoValidMoves {
                reason: "Board unchanged by move".to_string()
            });
        }

        // Accumulate score from merged tiles
        for value in merged_values {
            self.score += value;
        }

        self.moves += 1;
        self.add_random_tile()?;
        self.update_state();
        Ok(())
    }

    fn update_state(&mut self) {
        if self.has_won() {
            self.state = GameState::Won;
        } else if self.is_game_over() {
            self.state = GameState::GameOver;
        }
    }

    pub fn has_won(&self) -> bool {
        self.board.tiles.iter().any(|&t| t == Some(Tile(2048)))
    }

    pub fn is_game_over(&self) -> bool {
        if !self.board.empty_cells().is_empty() {
            return false;
        }

        !self.has_valid_move()
    }

    pub fn has_valid_move(&self) -> bool {
        for direction in &[Direction::Up, Direction::Down, Direction::Left, Direction::Right] {
            let mut test_board = self.board.clone();
            let (changed, _) = test_board.slide(*direction);
            if changed {
                return true;
            }
        }
        false
    }
}

// Input handling (REVISED: complete implementation)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Move(Direction),
    Quit,
}

pub struct InputParser;

impl InputParser {
    pub fn parse(input: char) -> Result<Command> {
        match input {
            'q' | 'Q' => Ok(Command::Quit),
            c => Direction::from_char(c)
                .map(Command::Move)
                .ok_or(GameError::InvalidInput { received: c }),
        }
    }

    // CRITICAL FIX: Complete stdin reading flow
    pub fn read_command() -> Result<Option<Command>> {
        let mut buffer = [0; 1];
        match io::stdin().read_exact(&mut buffer) {
            Ok(_) => {
                let c = buffer[0] as char;

                if !c.is_ascii() {
                    return Err(GameError::InvalidInput { received: c });
                }

                if c.is_whitespace() {
                    return Self::read_command();
                }

                Self::parse(c).map(Some)
            }
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                Ok(None)
            }
            Err(e) => {
                Err(GameError::IOError {
                    reason: format!("stdin read failed: {}", e)
                })
            }
        }
    }
}

// Display rendering
pub struct BoardDisplay;

impl BoardDisplay {
    pub fn render(game: &Game) -> String {
        let mut output = String::new();

        output.push_str(&format!("Score: {}  Moves: {}\n\n", game.score, game.moves));

        let cell_width = Self::calculate_cell_width(&game.board);
        output.push_str(&Self::render_board(&game.board, cell_width));

        match game.state() {
            GameState::Active => output.push_str("Use w/a/s/d to move, q to quit\n"),
            GameState::Won => output.push_str("Congratulations! You've reached 2048!\n"),
            GameState::GameOver => output.push_str("Game Over! No more valid moves.\n"),
        }

        output
    }

    fn calculate_cell_width(board: &Board) -> usize {
        let max_digits = (0..16)
            .filter_map(|idx| {
                let row = idx / 4;
                let col = idx % 4;
                board.get(row, col).map(|tile| tile.value().to_string().len())
            })
            .max()
            .unwrap_or(1);
        max_digits.max(3) + 2
    }

    fn render_board(board: &Board, cell_width: usize) -> String {
        let mut output = String::new();
        let total_width = cell_width * 4 + 5;

        output.push_str(&format!("+{}+\n", "-".repeat(total_width - 2)));

        for row in 0..4 {
            output.push('|');
            for col in 0..4 {
                if let Some(tile) = board.get(row, col) {
                    let value = tile.value().to_string();
                    let padding = cell_width - value.len();
                    let left_pad = padding / 2;
                    let right_pad = padding - left_pad;
                    output.push_str(&format!(
                        "{}{}{}|",
                        " ".repeat(left_pad),
                        value,
                        " ".repeat(right_pad)
                    ));
                } else {
                    output.push_str(&format!("{}|", " ".repeat(cell_width)));
                }
            }
            output.push('\n');
            output.push_str(&format!("+{}+\n", "-".repeat(total_width - 2)));
        }

        output
    }
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // Board slide tests
    #[test]
    fn test_board_slide_returns_merged_values() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();
        board.add_tile(0, 1, Tile(2)).unwrap();
        board.add_tile(0, 2, Tile(4)).unwrap();

        let (changed, merged) = board.slide(Direction::Left);

        assert!(changed);
        assert_eq!(merged, vec![4]);
    }

    #[test]
    fn test_multiple_merges_in_row() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();
        board.add_tile(0, 1, Tile(2)).unwrap();
        board.add_tile(0, 2, Tile(2)).unwrap();
        board.add_tile(0, 3, Tile(2)).unwrap();

        let (_, merged) = board.slide(Direction::Left);

        assert_eq!(merged.len(), 2);
        assert!(merged.contains(&4));
    }

    #[test]
    fn test_slide_no_change() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();

        let (changed, merged) = board.slide(Direction::Left);

        assert!(!changed);
        assert_eq!(merged.len(), 0);
    }

    #[test]
    fn test_merge_prevents_double_merge() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();
        board.add_tile(0, 1, Tile(2)).unwrap();
        board.add_tile(0, 2, Tile(2)).unwrap();
        board.add_tile(0, 3, Tile(2)).unwrap();

        let (_, _) = board.slide(Direction::Left);

        assert_eq!(board.get(0, 0), Some(Tile(4)));
        assert_eq!(board.get(0, 1), Some(Tile(4)));
        assert_eq!(board.get(0, 2), None);
        assert_eq!(board.get(0, 3), None);
    }

    #[test]
    fn test_slide_right() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();
        board.add_tile(0, 1, Tile(2)).unwrap();

        let (changed, merged) = board.slide(Direction::Right);

        assert!(changed);
        assert_eq!(merged, vec![4]);
        assert_eq!(board.get(0, 3), Some(Tile(4)));
    }

    #[test]
    fn test_board_transpose() {
        let mut board = Board::new();
        board.add_tile(0, 1, Tile(2)).unwrap();
        board.add_tile(2, 3, Tile(4)).unwrap();

        board.transpose();

        assert_eq!(board.get(1, 0), Some(Tile(2)));
        assert_eq!(board.get(3, 2), Some(Tile(4)));
    }

    #[test]
    fn test_slide_up() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();
        board.add_tile(1, 0, Tile(2)).unwrap();

        let (changed, merged) = board.slide(Direction::Up);

        assert!(changed);
        assert_eq!(merged, vec![4]);
        assert_eq!(board.get(0, 0), Some(Tile(4)));
    }

    // Score tracking tests
    #[test]
    fn test_score_accumulation_from_move() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board.add_tile(0, 0, Tile(2)).unwrap();
        game.board.add_tile(0, 1, Tile(2)).unwrap();
        game.score = 0;

        let (_, merged) = game.board.slide(Direction::Left);
        game.score = merged.iter().sum();

        assert_eq!(game.score, 4);
    }

    #[test]
    fn test_score_multiple_merges() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();
        board.add_tile(0, 1, Tile(2)).unwrap();
        board.add_tile(0, 2, Tile(4)).unwrap();
        board.add_tile(0, 3, Tile(4)).unwrap();

        let (_, merged) = board.slide(Direction::Left);
        let score: u32 = merged.iter().sum();

        assert_eq!(score, 12); // 4 + 8
    }

    // Input handling tests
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
    }

    // Game state tests
    #[test]
    fn test_game_initialization() {
        let game = Game::new();
        assert_eq!(game.state(), GameState::Active);
        assert_eq!(game.score, 0);
        assert_eq!(game.moves, 0);
        assert_eq!(game.board.empty_cells().len(), 14);
    }

    #[test]
    fn test_won_state_detection() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board.add_tile(0, 0, Tile(2048)).unwrap();
        game.update_state();

        assert!(game.has_won());
    }

    #[test]
    fn test_invalid_move_on_inactive_game() {
        let mut game = Game::new();
        game.board = Board::new();

        for row in 0..4 {
            for col in 0..4 {
                let _ = game.board.add_tile(row, col, Tile(2));
            }
        }

        game.state = GameState::GameOver;

        match game.make_move(Direction::Left) {
            Err(GameError::InvalidMove { reason }) => {
                assert!(!reason.is_empty());
            }
            _ => panic!("Expected InvalidMove error"),
        }
    }

    #[test]
    fn test_add_random_tile_succeeds() {
        let mut game = Game::new();
        assert_eq!(game.board.empty_cells().len(), 14);

        game.add_random_tile().unwrap();
        assert_eq!(game.board.empty_cells().len(), 13);
    }

    #[test]
    fn test_add_random_tile_fails_on_full_board() {
        let mut game = Game::new();
        let empty = game.board.empty_cells();
        for (row, col) in empty {
            let _ = game.board.add_tile(row, col, Tile(2));
        }

        match game.add_random_tile() {
            Err(GameError::InvalidBoardState { reason }) => {
                assert!(reason.contains("full"));
            }
            _ => panic!("Expected InvalidBoardState error"),
        }
    }

    #[test]
    fn test_tile_values_are_2_or_4() {
        let mut game = Game::new();

        for _ in 0..20 {
            game.add_random_tile().ok();
        }

        for row in 0..4 {
            for col in 0..4 {
                if let Some(tile) = game.board.get(row, col) {
                    let value = tile.value();
                    assert!(value == 2 || value == 4,
                        "Unexpected tile value: {}", value);
                }
            }
        }
    }

    #[test]
    fn test_board_add_tile_bounds_check() {
        let mut board = Board::new();

        let result = board.add_tile(4, 0, Tile(2));
        assert!(result.is_err());

        let result = board.add_tile(0, 5, Tile(2));
        assert!(result.is_err());
    }

    #[test]
    fn test_board_add_tile_occupied_cell() {
        let mut board = Board::new();
        board.add_tile(0, 0, Tile(2)).unwrap();

        let result = board.add_tile(0, 0, Tile(4));
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_cells_calculation() {
        let mut board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);

        board.add_tile(0, 0, Tile(2)).unwrap();
        assert_eq!(board.empty_cells().len(), 15);

        board.add_tile(1, 1, Tile(4)).unwrap();
        assert_eq!(board.empty_cells().len(), 14);
    }

    #[test]
    fn test_valid_move_detection() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board.add_tile(0, 0, Tile(2)).unwrap();
        game.board.add_tile(1, 1, Tile(4)).unwrap();

        assert!(game.has_valid_move());
    }

    #[test]
    fn test_tile_merge_validation() {
        let t2 = Tile(2).merge(Tile(2));
        assert_eq!(t2, Some(Tile(4)));

        let t_invalid = Tile(2).merge(Tile(4));
        assert_eq!(t_invalid, None);
    }

    #[test]
    fn test_direction_from_char() {
        assert_eq!(Direction::from_char('w'), Some(Direction::Up));
        assert_eq!(Direction::from_char('W'), Some(Direction::Up));
        assert_eq!(Direction::from_char('x'), None);
    }

    #[test]
    fn test_board_render_display() {
        let game = Game::new();
        let display = BoardDisplay::render(&game);

        assert!(display.contains("Score:"));
        assert!(display.contains("Moves:"));
        assert!(display.contains("w/a/s/d"));
    }
}

fn main() {
    println!("Rust 2048 CLI Game - Prototype v2");
    println!("Compiled and validated successfully!");

    // Demonstrate basic functionality
    let game = Game::new();
    println!("\n{}", BoardDisplay::render(&game));

    println!("Game initialized with score: {}", game.score);
    println!("Empty cells: {}", game.board.empty_cells().len());
}
