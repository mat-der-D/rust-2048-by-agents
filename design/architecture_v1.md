# Rust 2048 CLI Game - Architecture Design v1

## Executive Summary

This document outlines a clean, idiomatic Rust architecture for a 2048 CLI game. The design follows Rust best practices with:
- Strong type safety through custom error types and enums
- Clear separation of concerns across modules
- Efficient algorithms for game logic
- Comprehensive testing strategy with ≥80% coverage target
- ASCII rendering supporting dynamic tile sizes

**Constraints:**
- 4x4 grid-based gameplay
- w/a/s/d/q keyboard controls
- CLI-based interface
- Win condition: reach 2048 tile
- Game over: no valid moves available

---

## 1. Architecture Overview

### 1.1 Layered Architecture Pattern

```
┌─────────────────────────────────────────────┐
│         Main Game Loop (main.rs)            │ Orchestration
├─────────────────────────────────────────────┤
│  Input Handler (input module)               │ I/O Handling
├─────────────────────────────────────────────┤
│  Game Logic (game module)                   │ Core Business Logic
│  - Board Operations                         │
│  - Move Processing                          │
│  - Merge Mechanics                          │
│  - State Management                         │
├─────────────────────────────────────────────┤
│  Display/Rendering (display module)         │ Output Formatting
├─────────────────────────────────────────────┤
│  Error Types (error module)                 │ Error Handling
└─────────────────────────────────────────────┘
```

### 1.2 Key Design Principles

1. **Immutability First**: Game state transformations return new states rather than mutating
2. **Type Safety**: Use strong types for game states, moves, directions
3. **Fail-Fast**: Explicit error handling with custom error types
4. **Separation of Concerns**: Each module has a single, well-defined responsibility
5. **Testability**: Pure functions enable comprehensive unit testing
6. **Idiomatic Rust**: Leverage pattern matching, option/result types, and trait-based design

---

## 2. Module Structure

### 2.1 Module Organization

```
src/
├── main.rs              # Game loop and orchestration
├── error.rs             # Custom error types
├── input.rs             # Input processing and command parsing
├── game/
│   ├── mod.rs           # Game engine and state management
│   ├── board.rs         # Board data structure and operations
│   ├── tile.rs          # Tile value representation
│   ├── direction.rs     # Direction enum and operations
│   └── state.rs         # Game state transitions
├── display.rs           # Board rendering and formatting
└── lib.rs               # Library exports and module declarations
```

### 2.2 Module Responsibilities

| Module | Responsibility | Key Types |
|--------|-----------------|-----------|
| `error` | Error type definitions | `GameError`, `Result<T>` |
| `input` | Parse user commands | `Command`, `InputParser` |
| `game` | Core game logic | `Game`, `Board`, `Tile`, `Direction` |
| `display` | Render board state | `BoardDisplay`, `Renderer` |
| `main` | Game loop and orchestration | Loop control, I/O coordination |

---

## 3. Core Data Structures

### 3.1 Error Types

```rust
// src/error.rs

/// Comprehensive error type for game operations
#[derive(Debug, Clone, Copy)]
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
    // User-friendly error messages
}

// Result type alias for convenience
pub type Result<T> = std::result::Result<T, GameError>;
```

### 3.2 Game State Types

```rust
// src/game/tile.rs

/// Represents a single tile value on the board
/// Valid values are powers of 2: 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, ...
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile(pub u32);

impl Tile {
    pub fn new(value: u32) -> Option<Tile> {
        // Validate power of 2
        if value > 0 && (value & (value - 1)) == 0 {
            Some(Tile(value))
        } else {
            None
        }
    }

    pub fn value(&self) -> u32 { self.0 }
    pub fn merge(self, other: Self) -> Option<Tile> {
        // Merge two identical tiles into one of double value
        if self == other {
            Tile::new(self.0 * 2)
        } else {
            None
        }
    }
}

// src/game/direction.rs

/// Represents a movement direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn from_char(c: char) -> Option<Direction> {
        match c {
            'w' | 'W' => Some(Direction::Up),
            'a' | 'A' => Some(Direction::Left),
            's' | 'S' => Some(Direction::Down),
            'd' | 'D' => Some(Direction::Right),
            _ => None,
        }
    }
}
```

### 3.3 Board Representation

```rust
// src/game/board.rs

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
    fn set(&mut self, row: usize, col: usize, tile: Option<Tile>) {
        if row < 4 && col < 4 {
            self.tiles[row * 4 + col] = tile;
        }
    }

    /// Get all empty cells as (row, col) tuples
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

    /// Slide tiles in a direction and merge
    pub fn slide(&mut self, direction: Direction) -> bool {
        // Returns true if board changed (move was valid)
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

    // Slide implementations (see algorithms section)
}
```

### 3.4 Game State

```rust
// src/game/state.rs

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

// src/game/mod.rs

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
    /// Create a new game with two random initial tiles
    pub fn new() -> Self {
        let mut game = Game {
            board: Board::new(),
            state: GameState::Active,
            score: 0,
            moves: 0,
        };
        game.add_random_tile();
        game.add_random_tile();
        game
    }

    /// Add a random tile (2 or 4) to empty cell
    /// Returns error if board is full
    pub fn add_random_tile(&mut self) -> Result<()> {
        // 90% chance of 2, 10% chance of 4
    }

    /// Process a player move in given direction
    /// Returns error if move is invalid (no change)
    pub fn make_move(&mut self, direction: Direction) -> Result<()> {
        if self.state != GameState::Active {
            return Err(GameError::InvalidMove);
        }

        if !self.board.slide(direction) {
            return Err(GameError::NoValidMoves);
        }

        self.moves += 1;
        self.add_random_tile()?;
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
        for direction in &[Direction::Up, Direction::Down, Direction::Left, Direction::Right] {
            let mut test_board = self.board.clone();
            if test_board.slide(*direction) {
                return true;
            }
        }
        false
    }
}
```

### 3.5 Input Handling

```rust
// src/input.rs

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
        match input {
            'q' | 'Q' => Ok(Command::Quit),
            c => Direction::from_char(c)
                .map(Command::Move)
                .ok_or(GameError::InvalidInput),
        }
    }

    /// Read single character from stdin
    pub fn read_command() -> Result<Command> {
        // Handle platform-specific input reading
        // Return error on invalid input
    }
}
```

---

## 4. Key Algorithms

### 4.1 Slide Algorithm (Left Direction)

The slide-left algorithm is the foundation for all directional sliding. Other directions can be implemented by rotating the board or adapting indices.

**Algorithm Pseudocode:**

```
FUNCTION slide_left(board):
    changed = false

    FOR each row (0 to 3):
        // Step 1: Compress - move all tiles left, removing gaps
        compressed = compress_row(board[row])

        // Step 2: Merge - combine adjacent identical tiles
        merged = merge_row(compressed)

        // Step 3: Compress again - fill gaps created by merging
        final = compress_row(merged)

        // Step 4: Update board and detect change
        if final != board[row]:
            changed = true
            board[row] = final

    RETURN changed
```

**Detailed Row Operations:**

```rust
// src/game/board.rs

/// Compress a row by removing None values (shift tiles left)
/// Example: [Some(2), None, Some(4), None] → [Some(2), Some(4), None, None]
fn compress_row(row: [Option<Tile>; 4]) -> [Option<Tile>; 4] {
    let mut tiles: Vec<Tile> = row.iter()
        .filter_map(|&t| t)
        .collect();

    let mut result = [None; 4];
    for (i, &tile) in tiles.iter().enumerate() {
        result[i] = Some(tile);
    }
    result
}

/// Merge adjacent identical tiles in a row
/// Example: [Some(2), Some(2), Some(4), None] → [Some(4), Some(4), None, None]
fn merge_row(row: [Option<Tile>; 4]) -> [Option<Tile>; 4] {
    let mut result = row;
    let mut i = 0;

    while i < 3 {
        match (result[i], result[i + 1]) {
            (Some(tile1), Some(tile2)) if tile1 == tile2 => {
                // Merge tiles
                result[i] = tile1.merge(tile2);
                result[i + 1] = None;
                i += 2; // Skip next position to avoid double merging
                self.score += result[i - 1].unwrap().value();
            }
            _ => i += 1,
        }
    }

    result
}

/// Complete left slide: compress → merge → compress
pub fn slide_left(&mut self) {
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
```

### 4.2 Right, Up, Down Slide Implementation

**Right Slide:** Reverse each row, slide left, reverse back
```rust
pub fn slide_right(&mut self) {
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
```

**Up/Down Slide:** Transpose board, slide left/right, transpose back
```rust
pub fn slide_up(&mut self) {
    self.transpose();
    self.slide_left();
    self.transpose();
}

pub fn slide_down(&mut self) {
    self.transpose();
    self.slide_right();
    self.transpose();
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
```

### 4.3 Random Tile Placement

```rust
// src/game/mod.rs

use rand::Rng;

pub fn add_random_tile(&mut self) -> Result<()> {
    let empty_cells = self.board.empty_cells();

    if empty_cells.is_empty() {
        return Err(GameError::InvalidBoardState);
    }

    let mut rng = rand::thread_rng();

    // Pick random empty cell
    let idx = rng.gen_range(0..empty_cells.len());
    let (row, col) = empty_cells[idx];

    // 90% chance of 2, 10% chance of 4
    let value = if rng.gen_bool(0.9) { 2 } else { 4 };
    let tile = Tile::new(value).unwrap();

    self.board.set(row, col, Some(tile));
    Ok(())
}
```

### 4.4 Win/Loss Detection

```rust
// src/game/mod.rs

pub fn has_valid_move(&self) -> bool {
    for &direction in &[Direction::Up, Direction::Down, Direction::Left, Direction::Right] {
        let mut test_board = self.board.clone();
        if test_board.slide(direction) {
            return true;
        }
    }
    false
}

pub fn is_game_over(&self) -> bool {
    // Game over if no empty cells AND no valid merges possible
    self.board.empty_cells().is_empty() && !self.has_valid_move()
}

pub fn has_won(&self) -> bool {
    self.board.tiles.iter().any(|&t| t == Some(Tile(2048)))
}
```

---

## 5. Display/Rendering Strategy

### 5.1 Board Rendering

```rust
// src/display.rs

pub struct BoardDisplay;

impl BoardDisplay {
    /// Render current game state to string
    pub fn render(game: &Game) -> String {
        let mut output = String::new();

        // Header
        output.push_str(&format!("Score: {}  Moves: {}\n\n", game.score, game.moves));

        // Render board with dynamic cell width
        let cell_width = Self::calculate_cell_width(&game.board);
        output.push_str(&Self::render_board(&game.board, cell_width));

        // Status message
        match game.state {
            GameState::Active => output.push_str("Use w/a/s/d to move, q to quit\n"),
            GameState::Won => output.push_str("Congratulations! You've reached 2048!\n"),
            GameState::GameOver => output.push_str("Game Over! No more valid moves.\n"),
        }

        output
    }

    /// Calculate cell width based on largest tile value
    fn calculate_cell_width(board: &Board) -> usize {
        let max_digits = board.tiles.iter()
            .filter_map(|t| t.map(|tile| tile.value().to_string().len()))
            .max()
            .unwrap_or(1);
        max_digits.max(3) + 2 // Minimum 3 chars + 2 padding
    }

    /// Render board grid with ASCII
    fn render_board(board: &Board, cell_width: usize) -> String {
        let mut output = String::new();
        let total_width = cell_width * 4 + 5; // 4 cells + 5 borders

        // Top border
        output.push_str(&"+".to_string() + &"-".repeat(total_width - 2) + "+\n");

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
            output.push_str(&"+".to_string() + &"-".repeat(total_width - 2) + "+\n");
        }

        output
    }
}
```

**Example Output:**
```
Score: 24  Moves: 3

+-------+-------+-------+-------+
|       |   2   |   4   |       |
+-------+-------+-------+-------+
|   2   |       |       |       |
+-------+-------+-------+-------+
|       |       |       |   2   |
+-------+-------+-------+-------+
|       |       |       |       |
+-------+-------+-------+-------+

Use w/a/s/d to move, q to quit
```

---

## 6. Error Handling Strategy

### 6.1 Error Types and Mapping

```rust
// src/error.rs

use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Debug, Clone, Copy)]
pub enum GameError {
    NoValidMoves,
    InvalidMove,
    InvalidInput,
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

pub type Result<T> = std::result::Result<T, GameError>;
```

### 6.2 Error Handling in Game Loop

```rust
// src/main.rs

fn main() -> error::Result<()> {
    let mut game = game::Game::new();

    loop {
        println!("{}", display::BoardDisplay::render(&game));

        let command = input::InputParser::read_command()?;

        match command {
            input::Command::Quit => break,
            input::Command::Move(direction) => {
                match game.make_move(direction) {
                    Ok(()) => {}, // Move succeeded
                    Err(e) => println!("Error: {}", e), // Show error but continue
                }
            }
        }
    }

    println!("Thanks for playing!");
    Ok(())
}
```

---

## 7. Testing Strategy

### 7.1 Unit Test Organization

**Test Structure:**
```
tests/
├── game_tests.rs          # Game logic tests
├── board_tests.rs         # Board operations tests
├── slide_tests.rs         # Slide/merge algorithm tests
├── input_tests.rs         # Input parsing tests
└── integration_tests.rs   # End-to-end game flow tests
```

### 7.2 Core Test Coverage

#### 7.2.1 Board Slide Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slide_left_no_change() {
        let mut board = Board::new();
        // Set up board with no possible slide left
        // board.set(0, 0, Some(Tile(2)));
        // board.set(0, 1, Some(Tile(4)));

        let changed = board.slide(Direction::Left);
        assert!(!changed);
    }

    #[test]
    fn test_slide_left_with_gap() {
        let mut board = Board::new();
        // board.set(0, 0, Some(Tile(2)));
        // board.set(0, 2, Some(Tile(4)));

        board.slide(Direction::Left);

        // After slide: 2, 4 should be adjacent
        assert_eq!(board.get(0, 0), Some(Tile(2)));
        assert_eq!(board.get(0, 1), Some(Tile(4)));
        assert_eq!(board.get(0, 2), None);
    }

    #[test]
    fn test_slide_left_with_merge() {
        let mut board = Board::new();
        // board.set(0, 0, Some(Tile(2)));
        // board.set(0, 1, Some(Tile(2)));
        // board.set(0, 2, Some(Tile(4)));

        board.slide(Direction::Left);

        // After merge: [4, 4, empty, empty]
        assert_eq!(board.get(0, 0), Some(Tile(4)));
        assert_eq!(board.get(0, 1), Some(Tile(4)));
        assert_eq!(board.get(0, 2), None);
    }

    #[test]
    fn test_slide_all_directions() {
        // Test that all directions work symmetrically
    }
}
```

#### 7.2.2 Tile Merge Tests

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_merge_identical_tiles() {
        let tile1 = Tile(2);
        let tile2 = Tile(2);
        assert_eq!(tile1.merge(tile2), Some(Tile(4)));
    }

    #[test]
    fn test_no_merge_different_tiles() {
        let tile1 = Tile(2);
        let tile2 = Tile(4);
        assert_eq!(tile1.merge(tile2), None);
    }

    #[test]
    fn test_large_number_merge() {
        let tile1 = Tile(1024);
        let tile2 = Tile(1024);
        assert_eq!(tile1.merge(tile2), Some(Tile(2048)));
    }
}
```

#### 7.2.3 Game State Tests

```rust
#[test]
fn test_game_initialization() {
    let game = Game::new();
    assert_eq!(game.state, GameState::Active);
    assert_eq!(game.score, 0);
    assert_eq!(game.moves, 0);
    // Should have exactly 2 tiles
    assert_eq!(game.board.empty_cells().len(), 14);
}

#[test]
fn test_game_over_detection() {
    let mut game = Game::new();
    // Fill board with no valid moves
    // game.board = create_no_moves_board();
    assert!(game.is_game_over());
}

#[test]
fn test_win_condition() {
    let mut game = Game::new();
    // Create board with 2048 tile
    // game.board.set(0, 0, Some(Tile(2048)));
    assert!(game.has_won());
}

#[test]
fn test_valid_move_detection() {
    let mut game = Game::new();
    // Create board with at least one valid move
    assert!(game.has_valid_move());
}
```

#### 7.2.4 Input Parser Tests

```rust
#[test]
fn test_parse_move_commands() {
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
fn test_parse_quit_command() {
    assert_eq!(InputParser::parse('q'), Ok(Command::Quit));
}

#[test]
fn test_parse_invalid_input() {
    assert!(InputParser::parse('x').is_err());
    assert!(InputParser::parse('1').is_err());
}

#[test]
fn test_case_insensitive() {
    assert_eq!(
        InputParser::parse('W'),
        InputParser::parse('w')
    );
}
```

### 7.3 Coverage Goals

**Target: ≥80% code coverage**

- Core game logic: 100% coverage
- Board operations: 100% coverage
- Slide/merge algorithms: 100% coverage
- Edge cases (empty board, full board, single tile): 90%+
- Display rendering: 70%+ (UI testing is less critical)
- Input parsing: 95%+

**Coverage Tools:**
```bash
# Using tarpaulin for coverage
cargo tarpaulin --out Html --timeout 300 --exclude-files tests/*
```

### 7.4 Test Execution Strategy

```bash
# Run all tests
cargo test --all

# Run tests with output
cargo test -- --nocapture

# Run specific test module
cargo test board::tests

# Run with coverage
cargo tarpaulin --timeout 300
```

---

## 8. Implementation Roadmap

### Phase 1: Core Infrastructure (5 min)
- Error types and Result alias
- Tile, Direction, Board data structures
- Basic board operations (get, set, empty_cells)

### Phase 2: Game Logic (5 min)
- Slide algorithms (left, and derived directions)
- Merge mechanics
- Game state transitions
- Win/loss detection

### Phase 3: I/O and Integration (3 min)
- Input parsing
- Display rendering
- Game loop
- Main executable

### Phase 4: Testing (2 min)
- Core algorithm tests
- State transition tests
- Integration tests

---

## 9. Key Implementation Notes

### 9.1 Performance Considerations

- **Board Representation**: Use 1D array [16 elements] for cache locality
- **Cloning**: Minimal cloning in hot paths (game loop)
- **String Building**: Use `String::with_capacity()` for rendering
- **Random Seed**: Use `thread_rng()` for single-threaded CLI app

### 9.2 Type Safety

```rust
// Use strong types to prevent bugs
impl Board {
    // DON'T expose raw index calculations
    pub fn get(&self, row: usize, col: usize) -> Option<Tile>

    // DO use explicit methods for operations
    pub fn slide(&mut self, direction: Direction) -> bool

    // DO validate inputs at boundaries
    pub fn set(&mut self, row: usize, col: usize, tile: Option<Tile>) {
        if row < 4 && col < 4 { /* ... */ }
    }
}
```

### 9.3 Testability Design

- Pure functions for algorithms (no side effects)
- Board can be created in test-specific states
- Direction enum enables exhaustive pattern matching
- Result types force explicit error handling

### 9.4 ASCII Rendering

```
Cell width calculation:
- Find maximum number of digits in any tile
- Add padding for readability (minimum 3 chars)
- Use borders to separate cells

Example (small numbers):
+---+---+---+---+
| 2 | 4 |   |   |
+---+---+---+---+

Example (large numbers):
+-------+-------+-------+-------+
| 2048  |  1024 |       |       |
+-------+-------+-------+-------+
```

---

## 10. Dependency Analysis

**Cargo.toml:**
```toml
[dependencies]
rand = "0.8"  # Random number generation

[dev-dependencies]
# Standard library testing sufficient for unit tests
```

**Rationale:**
- `rand` for true random tile generation
- No heavy dependencies to keep compile times quick
- Standard library provides sufficient testing infrastructure

---

## 11. Design Validation Checklist

- [x] Separates concerns across modules
- [x] Uses Rust idioms (enums, pattern matching, Result types)
- [x] Supports all required features (4x4 grid, w/a/s/d controls, merging, etc.)
- [x] Error handling strategy defined
- [x] Testing strategy covers ≥80% target
- [x] Display supports large numbers
- [x] Algorithms documented with pseudocode
- [x] Type-safe API design
- [x] Implementable in ~15 minutes
- [x] Extensible for future features

---

## 12. Potential Extensions (Post-MVP)

- Undo/redo functionality
- Game replay from move history
- Multiple difficulty levels (different win conditions: 512, 1024, etc.)
- Persistent high scores
- Alternative move modes (gravity vs. fill)
- Multiplayer/competitive modes
- Themes and customization

---

## Conclusion

This architecture provides a clean, type-safe foundation for a 2048 CLI game in Rust. The modular design enables independent testing of components while maintaining strong guarantees about correctness through Rust's type system. The algorithms are straightforward and well-documented, allowing for rapid implementation within the 15-minute timeframe while maintaining code quality and testability.
