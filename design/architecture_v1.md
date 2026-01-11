# 2048 Game - Rust Architecture Design v1

## 1. Module Structure

```
src/
├── main.rs              # Entry point, game loop orchestration
├── lib.rs               # Library root, re-exports public APIs
├── game.rs              # Game state and core game logic
├── board.rs             # Board data structure and movement logic
├── tile.rs              # Tile representation
├── input.rs             # Input handling and command parsing
├── display.rs           # ASCII rendering
└── error.rs             # Error types and Result aliases
```

### Module Responsibilities

- **main.rs**: Initializes the game, runs the main loop, handles user interaction flow
- **game.rs**: Manages game state (score, game over, victory), orchestrates board updates
- **board.rs**: Implements 4x4 grid, tile sliding/merging logic, random tile spawning
- **tile.rs**: Represents individual tile values (0 for empty, powers of 2)
- **input.rs**: Reads and parses single-character commands (w/a/s/d/q)
- **display.rs**: Renders the board and game status as ASCII art
- **error.rs**: Defines all error types for the application

## 2. Core Data Structures

### Tile (tile.rs)
```rust
/// Represents a single tile value
/// 0 represents an empty cell, other values must be powers of 2
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile(u32);

impl Tile {
    pub const EMPTY: Tile = Tile(0);

    pub fn new(value: u32) -> Result<Self>;
    pub fn value(&self) -> u32;
    pub fn is_empty(&self) -> bool;
    pub fn can_merge(&self, other: &Tile) -> bool;
    pub fn merge(&self, other: &Tile) -> Result<Tile>;
}
```

### Board (board.rs)
```rust
/// 4x4 game board
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    cells: [[Tile; 4]; 4],
}

impl Board {
    pub fn new() -> Self;
    pub fn get(&self, row: usize, col: usize) -> Option<Tile>;
    pub fn set(&mut self, row: usize, col: usize, tile: Tile);

    // Movement operations - return true if board changed
    pub fn slide_up(&mut self) -> Result<(bool, u32)>;    // (changed, score_gained)
    pub fn slide_down(&mut self) -> Result<(bool, u32)>;
    pub fn slide_left(&mut self) -> Result<(bool, u32)>;
    pub fn slide_right(&mut self) -> Result<(bool, u32)>;

    // Board state queries
    pub fn empty_cells(&self) -> Vec<(usize, usize)>;
    pub fn has_valid_moves(&self) -> bool;
    pub fn max_tile(&self) -> u32;

    // Tile spawning
    pub fn spawn_random_tile(&mut self) -> Result<()>;
}
```

### Game (game.rs)
```rust
/// Game state and controller
#[derive(Debug)]
pub struct Game {
    board: Board,
    score: u32,
    state: GameState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Won,      // Reached 2048 (or higher target)
    GameOver, // No valid moves
}

impl Game {
    pub fn new() -> Self;
    pub fn reset(&mut self);

    // Core game operations
    pub fn make_move(&mut self, direction: Direction) -> Result<()>;
    pub fn score(&self) -> u32;
    pub fn state(&self) -> GameState;
    pub fn board(&self) -> &Board;

    // Game state checks
    fn check_victory(&mut self);
    fn check_game_over(&mut self);
}
```

### Direction (game.rs)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

### Command (input.rs)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Move(Direction),
    Quit,
}
```

## 3. Key Traits and Their Methods

### Display Trait Implementation (display.rs)
```rust
use std::fmt;

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result;
}
```

### Default Trait Implementations
```rust
impl Default for Tile;
impl Default for Board;
impl Default for Game;
```

### Custom Traits
```rust
/// Trait for objects that can be displayed as ASCII art
pub trait AsciiDisplay {
    fn render(&self) -> String;
    fn render_with_status(&self, status: &str) -> String;
}

impl AsciiDisplay for Board;
impl AsciiDisplay for Game;
```

## 4. Error Types

```rust
/// Main error type for the game
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    /// Invalid tile value (not a power of 2)
    InvalidTileValue(u32),

    /// Cannot merge tiles with different values
    InvalidMerge { tile1: u32, tile2: u32 },

    /// Move is not valid (board would not change)
    InvalidMove(Direction),

    /// No empty cells available for spawning
    NoEmptyCells,

    /// Input/output error
    IoError(String),

    /// Invalid command character
    InvalidCommand(char),

    /// Board index out of bounds
    OutOfBounds { row: usize, col: usize },
}

impl std::fmt::Display for GameError;
impl std::error::Error for GameError;
impl From<std::io::Error> for GameError;

/// Convenience type alias
pub type GameResult<T> = Result<T, GameError>;
```

## 5. Main Game Loop Flow

```rust
// main.rs

fn main() -> GameResult<()> {
    let mut game = Game::new();

    // Display welcome message
    display::show_welcome();

    loop {
        // 1. Display current board state
        display::render_game(&game);

        // 2. Check game state
        match game.state() {
            GameState::Won => {
                display::show_victory(game.score());
                if !prompt_continue()? {
                    break;
                }
                // Allow continuing after winning
            }
            GameState::GameOver => {
                display::show_game_over(game.score());
                break;
            }
            GameState::Playing => {
                // Continue normal flow
            }
        }

        // 3. Get user input
        display::show_prompt();
        let command = input::read_command()?;

        // 4. Process command
        match command {
            Command::Quit => {
                display::show_goodbye();
                break;
            }
            Command::Move(direction) => {
                match game.make_move(direction) {
                    Ok(()) => {
                        // Move successful, loop continues
                    }
                    Err(GameError::InvalidMove(_)) => {
                        display::show_error("Invalid move! Try another direction.");
                        // Don't exit, just show error and continue
                    }
                    Err(e) => {
                        // Unexpected error
                        return Err(e);
                    }
                }
            }
        }
    }

    Ok(())
}
```

### Game Move Flow

```
User input (w/a/s/d)
    ↓
Parse to Direction
    ↓
Game::make_move(direction)
    ↓
Board::slide_<direction>()  → Returns (changed: bool, score_gained: u32)
    ↓
If changed:
    - Update score
    - Spawn random tile (2 or 4)
    - Check victory (max_tile >= 2048)
    - Check game over (no valid moves)
Else:
    - Return InvalidMove error
```

## 6. Testing Strategy

### Unit Tests

#### Tile Tests (tile.rs)
- Test tile creation with valid/invalid values
- Test empty tile behavior
- Test merge logic for same/different values
- Test merge score calculation

#### Board Tests (board.rs)
- Test board initialization (two starting tiles)
- Test sliding in all 4 directions with various board states
- Test merging during slides
- Test score calculation during moves
- Test empty cell detection
- Test valid move detection
- Test max tile calculation
- Test random tile spawning

#### Game Tests (game.rs)
- Test game initialization
- Test move processing
- Test score accumulation
- Test victory detection (2048 tile)
- Test game over detection
- Test invalid move handling

#### Input Tests (input.rs)
- Test valid command parsing (w/a/s/d/q)
- Test invalid command handling
- Test case sensitivity

#### Display Tests (display.rs)
- Test board rendering with various tile values
- Test large number formatting (4-5 digits)
- Test empty cell display

### Integration Tests (tests/ directory)

#### Full Game Flow Test
```rust
#[test]
fn test_complete_game_scenario() {
    // Create game with deterministic RNG for testing
    // Execute series of moves
    // Verify score, board state, game state
}
```

#### Win Condition Test
```rust
#[test]
fn test_victory_condition() {
    // Set up board with tiles near 2048
    // Execute move to create 2048
    // Verify GameState::Won
}
```

#### Game Over Test
```rust
#[test]
fn test_game_over_detection() {
    // Set up board with no valid moves
    // Verify GameState::GameOver
    // Verify has_valid_moves() returns false
}
```

### Test Coverage Goals

- Target: ≥ 80% code coverage
- Use `cargo-tarpaulin` or `cargo-llvm-cov` for coverage reporting
- Focus on:
  - All sliding directions and edge cases
  - Merge logic correctness
  - Score calculation accuracy
  - Game state transitions
  - Error handling paths

### Test Data Fixtures

Create helper functions for common test scenarios:
```rust
// tests/common/mod.rs
pub fn create_board_with_pattern(pattern: [[u32; 4]; 4]) -> Board;
pub fn create_full_board() -> Board;
pub fn create_winning_board() -> Board;
pub fn assert_boards_equal(expected: &Board, actual: &Board);
```

## 7. Key Design Decisions

### Rust Idioms

1. **Ownership**: Board owns tiles, Game owns board. Clear ownership hierarchy.
2. **Borrowing**: Display functions take `&Board` and `&Game` references.
3. **Error Handling**: Use `Result<T, GameError>` consistently, no panics in game logic.
4. **Immutability**: Board cells use Copy types (Tile), prefer immutable references.
5. **Iterators**: Use iterator chains for finding empty cells, checking valid moves.

### Simplicity

1. **Fixed Grid**: 4x4 array, not generic grid size (YAGNI principle).
2. **No External Dependencies**: Use std library only for core logic.
3. **Single Responsibility**: Each module has one clear purpose.
4. **No Over-Abstraction**: Direction is an enum, not a trait hierarchy.

### Testability

1. **Pure Functions**: Sliding logic can be tested without I/O.
2. **Dependency Injection**: Random number generation can be mocked for tests.
3. **Public Test Helpers**: Expose board creation from arrays for testing.
4. **Deterministic Tests**: Use seeded RNG for reproducible tests.

### Separation of Concerns

1. **Game Logic** (game.rs, board.rs): Pure game rules, no I/O.
2. **Presentation** (display.rs): All rendering logic isolated.
3. **Input** (input.rs): Command parsing separate from execution.
4. **Main Loop** (main.rs): Orchestrates components, minimal logic.

## 8. Victory Condition

**Victory**: Achieve a 2048 tile (or higher)

- When a tile reaches value 2048, set `GameState::Won`
- Display victory message but allow player to continue playing
- Player can quit or continue to higher scores
- Standard 2048 rules

## 9. Implementation Priority

### Phase 1: Core Data Structures
1. Tile with basic operations
2. Board with grid storage
3. Error types

### Phase 2: Movement Logic
1. Single-direction sliding (left)
2. Merging logic
3. Other three directions (reuse by rotation or mirroring)
4. Score calculation

### Phase 3: Game State
1. Game struct
2. Move processing
3. Victory/game over detection
4. Random tile spawning

### Phase 4: I/O
1. Display module (ASCII rendering)
2. Input module (command parsing)
3. Main loop integration

### Phase 5: Polish & Testing
1. Comprehensive tests
2. Error handling refinement
3. Documentation
4. Coverage verification

## 10. Notes

- Victory tile value: 2048 (standard game rules)
- New tile values: 90% chance of 2, 10% chance of 4
- Starting tiles: 2 random tiles on new game
- Board display: Use box-drawing characters or ASCII art
- Large numbers: Right-align in cells, support up to 5 digits (max 65536)
- Input: Case-insensitive w/a/s/d, single character read
- Invalid moves: Show error message, don't exit game
- Score: Sum of all merged tile values
