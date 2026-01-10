// Rust 2048 Prototype v1
// This prototype validates the core architecture design with a compilable implementation.
// Focus: Core logic validation, not completeness.

use std::fmt::{Display, Formatter, Result as FmtResult};

// ============================================================================
// ERROR TYPES
// ============================================================================

/// Comprehensive error type for game operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    /// No valid moves available in current board state
    NoValidMoves,
    /// Attempted invalid direction or malformed input
    InvalidMove,
    /// Input parsing failed (invalid command)
    InvalidInput,
    /// Board state inconsistency (should not occur in normal flow)
    InvalidBoardState,
}

impl Display for GameError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            GameError::NoValidMoves => write!(f, "Move failed: board unchanged"),
            GameError::InvalidMove => write!(f, "Invalid move: game not active"),
            GameError::InvalidInput => write!(f, "Invalid input: use w/a/s/d or q"),
            GameError::InvalidBoardState => write!(f, "Internal error: invalid board state"),
        }
    }
}

/// Result type alias for game operations
pub type Result<T> = std::result::Result<T, GameError>;

// ============================================================================
// TILE TYPE
// ============================================================================

/// Represents a single tile value on the board
/// Valid values are powers of 2: 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, ...
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile(u32);

impl Tile {
    /// Create a new tile with validation that it's a power of 2
    pub fn new(value: u32) -> Option<Tile> {
        // Validate power of 2: a power of 2 has exactly one bit set
        // Bitwise trick: n & (n - 1) == 0 for powers of 2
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
    /// Returns None if tiles don't have the same value
    pub fn merge(self, other: Self) -> Option<Tile> {
        if self == other {
            Tile::new(self.0 * 2)
        } else {
            None
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", self.0)
    }
}

// ============================================================================
// DIRECTION TYPE
// ============================================================================

/// Represents a movement direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Parse direction from character input (w/a/s/d)
    pub fn from_char(c: char) -> Option<Direction> {
        match c.to_ascii_lowercase() {
            'w' => Some(Direction::Up),
            'a' => Some(Direction::Left),
            's' => Some(Direction::Down),
            'd' => Some(Direction::Right),
            _ => None,
        }
    }
}

// ============================================================================
// BOARD TYPE
// ============================================================================

/// 4x4 game board storing tiles
/// Uses a 1D array for cache-friendly access
/// Index calculation: row * 4 + col for position (row, col)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// Tiles on the board: 16 cells for 4x4 grid
    /// None represents empty cell, Some(Tile) represents occupied cell
    tiles: [Option<Tile>; 16],
}

impl Board {
    /// Create an empty board
    pub fn new() -> Self {
        Board {
            tiles: [None; 16],
        }
    }

    /// Get tile at (row, col)
    pub fn get(&self, row: usize, col: usize) -> Option<Tile> {
        if row >= 4 || col >= 4 {
            None
        } else {
            self.tiles[row * 4 + col]
        }
    }

    /// Set tile at (row, col)
    pub fn set(&mut self, row: usize, col: usize, tile: Option<Tile>) {
        if row < 4 && col < 4 {
            self.tiles[row * 4 + col] = tile;
        }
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
    /// Returns true if board changed (move was valid)
    pub fn slide(&mut self, direction: Direction) -> bool {
        let original = self.clone();
        self.perform_slide(direction);
        self != &original
    }

    fn perform_slide(&mut self, direction: Direction) {
        match direction {
            Direction::Left => self.slide_left(),
            Direction::Right => self.slide_right(),
            Direction::Up => self.slide_up(),
            Direction::Down => self.slide_down(),
        }
    }

    // ========================================================================
    // SLIDE ALGORITHMS
    // ========================================================================

    /// Compress a row by removing None values (shift tiles left)
    /// Example: [Some(2), None, Some(4), None] → [Some(2), Some(4), None, None]
    fn compress_row(row: [Option<Tile>; 4]) -> [Option<Tile>; 4] {
        let mut result = [None; 4];
        let mut insert_idx = 0;

        for cell in row.iter() {
            if let Some(tile) = cell {
                result[insert_idx] = Some(*tile);
                insert_idx += 1;
            }
        }

        result
    }

    /// Merge adjacent identical tiles in a row
    /// Example: [Some(2), Some(2), Some(4), None] → [Some(4), Some(4), None, None]
    /// Note: Only one merge per position per move (no chain merging)
    fn merge_row(row: [Option<Tile>; 4]) -> [Option<Tile>; 4] {
        let mut result = row;
        let mut i = 0;

        while i < 3 {
            match (result[i], result[i + 1]) {
                (Some(tile1), Some(tile2)) if tile1 == tile2 => {
                    // Merge tiles: tile1 and tile2 are identical
                    result[i] = tile1.merge(tile2);
                    result[i + 1] = None;
                    i += 2; // Skip next position to avoid double merging
                }
                _ => i += 1,
            }
        }

        result
    }

    /// Slide all tiles left and merge adjacent identical tiles
    /// Algorithm: compress → merge → compress
    fn slide_left(&mut self) {
        for row in 0..4 {
            let row_tiles: [Option<Tile>; 4] = [
                self.get(row, 0),
                self.get(row, 1),
                self.get(row, 2),
                self.get(row, 3),
            ];

            let compressed = Self::compress_row(row_tiles);
            let merged = Self::merge_row(compressed);
            let final_row = Self::compress_row(merged);

            for col in 0..4 {
                self.set(row, col, final_row[col]);
            }
        }
    }

    /// Slide all tiles right and merge adjacent identical tiles
    /// Implementation: reverse each row, slide left, reverse back
    fn slide_right(&mut self) {
        for row in 0..4 {
            let row_tiles: [Option<Tile>; 4] = [
                self.get(row, 3),
                self.get(row, 2),
                self.get(row, 1),
                self.get(row, 0),
            ];

            let compressed = Self::compress_row(row_tiles);
            let merged = Self::merge_row(compressed);
            let final_row = Self::compress_row(merged);

            // Write back in reverse order
            for col in 0..4 {
                self.set(row, 3 - col, final_row[col]);
            }
        }
    }

    /// Slide all tiles up and merge adjacent identical tiles
    /// Implementation: transpose → slide left → transpose
    fn slide_up(&mut self) {
        self.transpose();
        self.slide_left();
        self.transpose();
    }

    /// Slide all tiles down and merge adjacent identical tiles
    /// Implementation: transpose → slide right → transpose
    fn slide_down(&mut self) {
        self.transpose();
        self.slide_right();
        self.transpose();
    }

    /// Transpose the board (swap rows and columns)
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

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// GAME STATE ENUM
// ============================================================================

/// Current game state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// Game is active and playable
    Active,
    /// Player has reached 2048 (win condition)
    Won,
    /// No more valid moves available (loss condition)
    GameOver,
}

// ============================================================================
// GAME ENGINE
// ============================================================================

/// Main game engine and state manager
#[derive(Debug, Clone)]
pub struct Game {
    /// Current board configuration
    pub board: Board,
    /// Current game state (Active/Won/GameOver)
    pub state: GameState,
    /// Current score (sum of merged tile values)
    pub score: u32,
    /// Number of moves made
    pub moves: u32,
}

impl Game {
    /// Create a new game
    /// Note: Prototype version does not add random tiles (for deterministic testing)
    pub fn new() -> Self {
        Game {
            board: Board::new(),
            state: GameState::Active,
            score: 0,
            moves: 0,
        }
    }

    /// Create a game with specific board state (for testing)
    pub fn with_board(board: Board) -> Self {
        Game {
            board,
            state: GameState::Active,
            score: 0,
            moves: 0,
        }
    }

    /// Process a player move in given direction
    /// Returns error if move is invalid (no change) or game is not active
    pub fn make_move(&mut self, direction: Direction) -> Result<()> {
        if self.state != GameState::Active {
            return Err(GameError::InvalidMove);
        }

        if !self.board.slide(direction) {
            return Err(GameError::NoValidMoves);
        }

        self.moves += 1;
        self.update_state();
        Ok(())
    }

    /// Check for win/loss conditions and update state
    fn update_state(&mut self) {
        if self.has_won() {
            self.state = GameState::Won;
        } else if self.is_game_over() {
            self.state = GameState::GameOver;
        }
    }

    /// Check if any tile equals 2048
    pub fn has_won(&self) -> bool {
        self.board.tiles.iter().any(|&t| t == Some(Tile(2048)))
    }

    /// Check if no valid moves available
    pub fn is_game_over(&self) -> bool {
        if !self.board.empty_cells().is_empty() {
            return false; // Can still add new tiles
        }

        // Check if any adjacent tiles can be merged
        !self.has_valid_move()
    }

    /// Check if at least one valid move exists
    pub fn has_valid_move(&self) -> bool {
        for &direction in &[Direction::Up, Direction::Down, Direction::Left, Direction::Right] {
            let mut test_board = self.board.clone();
            if test_board.slide(direction) {
                return true;
            }
        }
        false
    }

    /// Calculate score from a move (simplified for prototype)
    /// In full implementation, score would be accumulated during merge_row
    pub fn add_score(&mut self, amount: u32) {
        self.score += amount;
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// INPUT PARSING
// ============================================================================

/// Represents a user command
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Move in specified direction
    Move(Direction),
    /// Quit the game
    Quit,
}

/// Parses user input into commands
pub struct InputParser;

impl InputParser {
    /// Parse a single character into a command
    pub fn parse(input: char) -> Result<Command> {
        match input.to_ascii_lowercase() {
            'q' => Ok(Command::Quit),
            c => Direction::from_char(c)
                .map(Command::Move)
                .ok_or(GameError::InvalidInput),
        }
    }
}

// ============================================================================
// DISPLAY/RENDERING
// ============================================================================

/// Renders game state to displayable format
pub struct BoardDisplay;

impl BoardDisplay {
    /// Render current game state to string
    pub fn render(game: &Game) -> String {
        let mut output = String::with_capacity(500);

        // Header
        output.push_str(&format!("Score: {}  Moves: {}\n\n", game.score, game.moves));

        // Render board
        output.push_str(&Self::render_board(&game.board));

        // Status message
        match game.state {
            GameState::Active => output.push_str("Use w/a/s/d to move, q to quit\n"),
            GameState::Won => output.push_str("Congratulations! You've reached 2048!\n"),
            GameState::GameOver => output.push_str("Game Over! No more valid moves.\n"),
        }

        output
    }

    /// Render board grid with ASCII
    fn render_board(board: &Board) -> String {
        let mut output = String::new();

        // Top border
        output.push_str("+-------+-------+-------+-------+\n");

        for row in 0..4 {
            output.push('|');
            for col in 0..4 {
                if let Some(tile) = board.get(row, col) {
                    let value = tile.value().to_string();
                    let padding = 7 - value.len();
                    let left_pad = padding / 2;
                    let right_pad = padding - left_pad;
                    output.push_str(&format!(
                        "{}{}{}|",
                        " ".repeat(left_pad),
                        value,
                        " ".repeat(right_pad)
                    ));
                } else {
                    output.push_str("       |");
                }
            }
            output.push('\n');
            output.push_str("+-------+-------+-------+-------+\n");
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

    // ========================================================================
    // TILE TESTS
    // ========================================================================

    #[test]
    fn test_tile_creation_valid_powers_of_two() {
        assert_eq!(Tile::new(1).unwrap().value(), 1);
        assert_eq!(Tile::new(2).unwrap().value(), 2);
        assert_eq!(Tile::new(4).unwrap().value(), 4);
        assert_eq!(Tile::new(8).unwrap().value(), 8);
        assert_eq!(Tile::new(1024).unwrap().value(), 1024);
        assert_eq!(Tile::new(2048).unwrap().value(), 2048);
    }

    #[test]
    fn test_tile_creation_invalid_non_powers() {
        assert!(Tile::new(0).is_none());
        assert!(Tile::new(3).is_none());
        assert!(Tile::new(5).is_none());
        assert!(Tile::new(6).is_none());
        assert!(Tile::new(1000).is_none());
    }

    #[test]
    fn test_tile_merge_identical() {
        let tile1 = Tile(2);
        let tile2 = Tile(2);
        assert_eq!(tile1.merge(tile2), Some(Tile(4)));

        let tile1 = Tile(1024);
        let tile2 = Tile(1024);
        assert_eq!(tile1.merge(tile2), Some(Tile(2048)));
    }

    #[test]
    fn test_tile_merge_different() {
        let tile1 = Tile(2);
        let tile2 = Tile(4);
        assert_eq!(tile1.merge(tile2), None);

        let tile1 = Tile(8);
        let tile2 = Tile(16);
        assert_eq!(tile1.merge(tile2), None);
    }

    // ========================================================================
    // DIRECTION TESTS
    // ========================================================================

    #[test]
    fn test_direction_from_char() {
        assert_eq!(Direction::from_char('w'), Some(Direction::Up));
        assert_eq!(Direction::from_char('a'), Some(Direction::Left));
        assert_eq!(Direction::from_char('s'), Some(Direction::Down));
        assert_eq!(Direction::from_char('d'), Some(Direction::Right));
    }

    #[test]
    fn test_direction_case_insensitive() {
        assert_eq!(Direction::from_char('W'), Some(Direction::Up));
        assert_eq!(Direction::from_char('A'), Some(Direction::Left));
        assert_eq!(Direction::from_char('S'), Some(Direction::Down));
        assert_eq!(Direction::from_char('D'), Some(Direction::Right));
    }

    #[test]
    fn test_direction_invalid() {
        assert_eq!(Direction::from_char('x'), None);
        assert_eq!(Direction::from_char('1'), None);
        assert_eq!(Direction::from_char('!'), None);
    }

    // ========================================================================
    // BOARD TESTS
    // ========================================================================

    #[test]
    fn test_board_empty_creation() {
        let board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);
    }

    #[test]
    fn test_board_get_set() {
        let mut board = Board::new();
        let tile = Tile(2);

        board.set(0, 0, Some(tile));
        assert_eq!(board.get(0, 0), Some(tile));

        board.set(3, 3, Some(tile));
        assert_eq!(board.get(3, 3), Some(tile));
    }

    #[test]
    fn test_board_get_bounds_checking() {
        let board = Board::new();
        assert_eq!(board.get(4, 0), None);
        assert_eq!(board.get(0, 4), None);
        assert_eq!(board.get(5, 5), None);
    }

    #[test]
    fn test_board_empty_cells_tracking() {
        let mut board = Board::new();
        assert_eq!(board.empty_cells().len(), 16);

        board.set(0, 0, Some(Tile(2)));
        assert_eq!(board.empty_cells().len(), 15);

        board.set(0, 1, Some(Tile(4)));
        assert_eq!(board.empty_cells().len(), 14);
    }

    // ========================================================================
    // SLIDE ALGORITHM TESTS
    // ========================================================================

    #[test]
    fn test_slide_left_with_gap() {
        let mut board = Board::new();
        board.set(0, 0, Some(Tile(2)));
        board.set(0, 2, Some(Tile(4)));

        let changed = board.slide(Direction::Left);
        assert!(changed);

        // After slide: tiles should be adjacent
        assert_eq!(board.get(0, 0), Some(Tile(2)));
        assert_eq!(board.get(0, 1), Some(Tile(4)));
        assert_eq!(board.get(0, 2), None);
        assert_eq!(board.get(0, 3), None);
    }

    #[test]
    fn test_slide_left_with_merge() {
        let mut board = Board::new();
        board.set(0, 0, Some(Tile(2)));
        board.set(0, 1, Some(Tile(2)));
        board.set(0, 2, Some(Tile(4)));

        let changed = board.slide(Direction::Left);
        assert!(changed);

        // After merge: [4, 4, empty, empty]
        assert_eq!(board.get(0, 0), Some(Tile(4)));
        assert_eq!(board.get(0, 1), Some(Tile(4)));
        assert_eq!(board.get(0, 2), None);
        assert_eq!(board.get(0, 3), None);
    }

    #[test]
    fn test_slide_left_no_change() {
        let mut board = Board::new();
        board.set(0, 0, Some(Tile(2)));
        board.set(0, 1, Some(Tile(4)));
        board.set(0, 2, Some(Tile(8)));

        let changed = board.slide(Direction::Left);
        assert!(!changed); // Already in leftmost position
    }

    #[test]
    fn test_slide_right() {
        let mut board = Board::new();
        board.set(0, 0, Some(Tile(2)));
        board.set(0, 2, Some(Tile(4)));

        let changed = board.slide(Direction::Right);
        assert!(changed);

        // After slide right: tiles should be on right side
        assert_eq!(board.get(0, 0), None);
        assert_eq!(board.get(0, 1), None);
        assert_eq!(board.get(0, 2), Some(Tile(2)));
        assert_eq!(board.get(0, 3), Some(Tile(4)));
    }

    #[test]
    fn test_slide_up() {
        let mut board = Board::new();
        board.set(0, 0, Some(Tile(2)));
        board.set(2, 0, Some(Tile(4)));

        let changed = board.slide(Direction::Up);
        assert!(changed);

        // After slide up: tiles should be at top
        assert_eq!(board.get(0, 0), Some(Tile(2)));
        assert_eq!(board.get(1, 0), Some(Tile(4)));
        assert_eq!(board.get(2, 0), None);
    }

    #[test]
    fn test_slide_down() {
        let mut board = Board::new();
        board.set(0, 0, Some(Tile(2)));
        board.set(2, 0, Some(Tile(4)));

        let changed = board.slide(Direction::Down);
        assert!(changed);

        // After slide down: tiles should be at bottom
        assert_eq!(board.get(0, 0), None);
        assert_eq!(board.get(2, 0), Some(Tile(2)));
        assert_eq!(board.get(3, 0), Some(Tile(4)));
    }

    // ========================================================================
    // GAME STATE TESTS
    // ========================================================================

    #[test]
    fn test_game_initialization() {
        let game = Game::new();
        assert_eq!(game.state, GameState::Active);
        assert_eq!(game.score, 0);
        assert_eq!(game.moves, 0);
        assert_eq!(game.board.empty_cells().len(), 16);
    }

    #[test]
    fn test_game_make_move_valid() {
        let mut game = Game::new();
        game.board.set(0, 0, Some(Tile(2)));
        game.board.set(0, 2, Some(Tile(4)));

        let result = game.make_move(Direction::Left);
        assert!(result.is_ok());
        assert_eq!(game.moves, 1);
    }

    #[test]
    fn test_game_make_move_invalid_board_unchanged() {
        let mut game = Game::new();
        // Set tile already on the right edge - cannot move right
        game.board.set(0, 3, Some(Tile(2)));

        let result = game.make_move(Direction::Right);
        assert_eq!(result, Err(GameError::NoValidMoves));
        assert_eq!(game.moves, 0);
    }

    #[test]
    fn test_game_make_move_when_game_over() {
        let mut game = Game::new();
        game.state = GameState::GameOver;

        let result = game.make_move(Direction::Left);
        assert_eq!(result, Err(GameError::InvalidMove));
    }

    #[test]
    fn test_game_has_won() {
        let mut game = Game::new();
        assert!(!game.has_won());

        game.board.set(0, 0, Some(Tile(2048)));
        assert!(game.has_won());
    }

    #[test]
    fn test_game_is_game_over() {
        let mut game = Game::new();
        assert!(!game.is_game_over()); // Has empty cells

        // Fill entire board with different values (no merges possible)
        game.board.set(0, 0, Some(Tile(2)));
        game.board.set(0, 1, Some(Tile(4)));
        game.board.set(0, 2, Some(Tile(8)));
        game.board.set(0, 3, Some(Tile(16)));
        game.board.set(1, 0, Some(Tile(32)));
        game.board.set(1, 1, Some(Tile(64)));
        game.board.set(1, 2, Some(Tile(128)));
        game.board.set(1, 3, Some(Tile(256)));
        game.board.set(2, 0, Some(Tile(512)));
        game.board.set(2, 1, Some(Tile(1024)));
        game.board.set(2, 2, Some(Tile(2)));
        game.board.set(2, 3, Some(Tile(4)));
        game.board.set(3, 0, Some(Tile(8)));
        game.board.set(3, 1, Some(Tile(16)));
        game.board.set(3, 2, Some(Tile(32)));
        game.board.set(3, 3, Some(Tile(64)));

        assert!(game.is_game_over());
    }

    #[test]
    fn test_game_has_valid_move() {
        let mut game = Game::new();
        game.board.set(0, 0, Some(Tile(2)));
        game.board.set(0, 1, Some(Tile(2)));

        assert!(game.has_valid_move()); // Can merge left
    }

    // ========================================================================
    // INPUT PARSING TESTS
    // ========================================================================

    #[test]
    fn test_input_parser_move_commands() {
        assert_eq!(
            InputParser::parse('w'),
            Ok(Command::Move(Direction::Up))
        );
        assert_eq!(
            InputParser::parse('a'),
            Ok(Command::Move(Direction::Left))
        );
        assert_eq!(
            InputParser::parse('s'),
            Ok(Command::Move(Direction::Down))
        );
        assert_eq!(
            InputParser::parse('d'),
            Ok(Command::Move(Direction::Right))
        );
    }

    #[test]
    fn test_input_parser_quit_command() {
        assert_eq!(InputParser::parse('q'), Ok(Command::Quit));
    }

    #[test]
    fn test_input_parser_quit_case_insensitive() {
        assert_eq!(InputParser::parse('Q'), Ok(Command::Quit));
    }

    #[test]
    fn test_input_parser_invalid() {
        assert_eq!(InputParser::parse('x'), Err(GameError::InvalidInput));
        assert_eq!(InputParser::parse('1'), Err(GameError::InvalidInput));
        assert_eq!(InputParser::parse('!'), Err(GameError::InvalidInput));
    }
}

fn main() {
    println!("2048 Prototype Validation");
    println!("Run with: cargo test --lib prototype_v1");
}
