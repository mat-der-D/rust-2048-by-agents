// 2048 Game - Validation Prototype v1
// This prototype validates the architecture design with minimal implementations

use std::fmt;
use std::io::{self, BufRead, Write};

// ============================================================================
// ERROR TYPES (error.rs)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    InvalidTileValue(u32),
    InvalidMerge { tile1: u32, tile2: u32 },
    InvalidMove(Direction),
    NoEmptyCells,
    IoError(String),
    InvalidCommand(char),
    OutOfBounds { row: usize, col: usize },
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GameError::InvalidTileValue(v) => write!(f, "Invalid tile value: {}", v),
            GameError::InvalidMerge { tile1, tile2 } => {
                write!(f, "Cannot merge tiles {} and {}", tile1, tile2)
            }
            GameError::InvalidMove(dir) => write!(f, "Invalid move: {:?}", dir),
            GameError::NoEmptyCells => write!(f, "No empty cells available"),
            GameError::IoError(msg) => write!(f, "I/O error: {}", msg),
            GameError::InvalidCommand(c) => write!(f, "Invalid command: {}", c),
            GameError::OutOfBounds { row, col } => {
                write!(f, "Board index out of bounds: ({}, {})", row, col)
            }
        }
    }
}

impl std::error::Error for GameError {}

impl From<io::Error> for GameError {
    fn from(err: io::Error) -> Self {
        GameError::IoError(err.to_string())
    }
}

pub type GameResult<T> = Result<T, GameError>;

// ============================================================================
// TILE (tile.rs)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile(u32);

impl Tile {
    pub const EMPTY: Tile = Tile(0);

    pub fn new(value: u32) -> GameResult<Self> {
        if value == 0 || (value & (value - 1)) == 0 && value <= 65536 {
            Ok(Tile(value))
        } else {
            Err(GameError::InvalidTileValue(value))
        }
    }

    pub fn value(&self) -> u32 {
        self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }

    pub fn can_merge(&self, other: &Tile) -> bool {
        !self.is_empty() && self.0 == other.0
    }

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

// ============================================================================
// BOARD (board.rs)
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    cells: [[Tile; 4]; 4],
}

impl Board {
    pub fn new() -> Self {
        let mut board = Board {
            cells: [[Tile::EMPTY; 4]; 4],
        };
        // Spawn two initial tiles (simplified for prototype)
        board.cells[0][0] = Tile(2);
        board.cells[1][1] = Tile(2);
        board
    }

    pub fn get(&self, row: usize, col: usize) -> Option<Tile> {
        if row < 4 && col < 4 {
            Some(self.cells[row][col])
        } else {
            None
        }
    }

    pub fn set(&mut self, row: usize, col: usize, tile: Tile) {
        if row < 4 && col < 4 {
            self.cells[row][col] = tile;
        }
    }

    // Movement operations - return (changed, score_gained)
    pub fn slide_up(&mut self) -> GameResult<(bool, u32)> {
        // Simplified implementation for prototype
        Ok((false, 0))
    }

    pub fn slide_down(&mut self) -> GameResult<(bool, u32)> {
        Ok((false, 0))
    }

    pub fn slide_left(&mut self) -> GameResult<(bool, u32)> {
        let mut changed = false;
        let mut score_gained = 0u32;

        // Process each row
        for row in 0..4 {
            let mut new_row = [Tile::EMPTY; 4];
            let mut target_col = 0;
            let mut last_merged_col = None;

            // Collect non-empty tiles
            for col in 0..4 {
                let tile = self.cells[row][col];
                if !tile.is_empty() {
                    // Try to merge with previous tile
                    if target_col > 0 && last_merged_col != Some(target_col - 1) {
                        if new_row[target_col - 1].can_merge(&tile) {
                            new_row[target_col - 1] = new_row[target_col - 1].merge(&tile)?;
                            score_gained += new_row[target_col - 1].value();
                            last_merged_col = Some(target_col - 1);
                            changed = true;
                            continue;
                        }
                    }
                    // Place tile
                    new_row[target_col] = tile;
                    if target_col != col {
                        changed = true;
                    }
                    target_col += 1;
                }
            }

            if changed || new_row != self.cells[row] {
                changed = true;
                self.cells[row] = new_row;
            }
        }

        Ok((changed, score_gained))
    }

    pub fn slide_right(&mut self) -> GameResult<(bool, u32)> {
        Ok((false, 0))
    }

    pub fn empty_cells(&self) -> Vec<(usize, usize)> {
        let mut empties = Vec::new();
        for row in 0..4 {
            for col in 0..4 {
                if self.cells[row][col].is_empty() {
                    empties.push((row, col));
                }
            }
        }
        empties
    }

    pub fn has_valid_moves(&self) -> bool {
        // Check for empty cells
        if !self.empty_cells().is_empty() {
            return true;
        }

        // Check for adjacent mergeable tiles
        for row in 0..4 {
            for col in 0..4 {
                let current = self.cells[row][col];
                // Check right
                if col < 3 && current.can_merge(&self.cells[row][col + 1]) {
                    return true;
                }
                // Check down
                if row < 3 && current.can_merge(&self.cells[row + 1][col]) {
                    return true;
                }
            }
        }
        false
    }

    pub fn max_tile(&self) -> u32 {
        let mut max = 0;
        for row in 0..4 {
            for col in 0..4 {
                max = max.max(self.cells[row][col].value());
            }
        }
        max
    }

    pub fn spawn_random_tile(&mut self) -> GameResult<()> {
        let empties = self.empty_cells();
        if empties.is_empty() {
            return Err(GameError::NoEmptyCells);
        }

        // Simplified: always spawn 2 at first empty position
        let (row, col) = empties[0];
        self.cells[row][col] = Tile(2);
        Ok(())
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// GAME (game.rs)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Won,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
pub struct Game {
    board: Board,
    score: u32,
    state: GameState,
}

impl Game {
    pub fn new() -> Self {
        Game {
            board: Board::new(),
            score: 0,
            state: GameState::Playing,
        }
    }

    pub fn reset(&mut self) {
        self.board = Board::new();
        self.score = 0;
        self.state = GameState::Playing;
    }

    pub fn make_move(&mut self, direction: Direction) -> GameResult<()> {
        if self.state == GameState::GameOver {
            return Err(GameError::InvalidMove(direction));
        }

        let (changed, score_gained) = match direction {
            Direction::Up => self.board.slide_up()?,
            Direction::Down => self.board.slide_down()?,
            Direction::Left => self.board.slide_left()?,
            Direction::Right => self.board.slide_right()?,
        };

        if !changed {
            return Err(GameError::InvalidMove(direction));
        }

        self.score += score_gained;
        self.board.spawn_random_tile()?;
        self.check_victory();
        self.check_game_over();

        Ok(())
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    fn check_victory(&mut self) {
        if self.state != GameState::Playing {
            return;
        }
        if self.board.max_tile() >= 2048 {
            self.state = GameState::Won;
        }
    }

    fn check_game_over(&mut self) {
        if self.state == GameState::GameOver {
            return;
        }
        if !self.board.has_valid_moves() {
            self.state = GameState::GameOver;
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// INPUT (input.rs)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Move(Direction),
    Quit,
}

pub fn read_command() -> GameResult<Command> {
    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line)?;

    let ch = line.trim().chars().next().unwrap_or('\0');
    match ch.to_ascii_lowercase() {
        'w' => Ok(Command::Move(Direction::Up)),
        'a' => Ok(Command::Move(Direction::Left)),
        's' => Ok(Command::Move(Direction::Down)),
        'd' => Ok(Command::Move(Direction::Right)),
        'q' => Ok(Command::Quit),
        _ => Err(GameError::InvalidCommand(ch)),
    }
}

// ============================================================================
// DISPLAY (display.rs)
// ============================================================================

pub trait AsciiDisplay {
    fn render(&self) -> String;
    fn render_with_status(&self, status: &str) -> String;
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in 0..4 {
            write!(f, "[")?;
            for col in 0..4 {
                let val = self.cells[row][col].value();
                if col > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:5}", val)?;
            }
            writeln!(f, "]")?;
        }
        Ok(())
    }
}

impl AsciiDisplay for Board {
    fn render(&self) -> String {
        format!("{}", self)
    }

    fn render_with_status(&self, status: &str) -> String {
        format!("{}\n{}", self, status)
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Score: {}", self.score)?;
        writeln!(f, "State: {:?}", self.state)?;
        write!(f, "{}", self.board)
    }
}

impl AsciiDisplay for Game {
    fn render(&self) -> String {
        format!("{}", self)
    }

    fn render_with_status(&self, status: &str) -> String {
        format!("{}\n{}", self, status)
    }
}

pub fn show_welcome() {
    println!("=== 2048 Game ===");
    println!("Use w/a/s/d to move, q to quit");
    println!();
}

pub fn show_prompt() {
    print!("> ");
    io::stdout().flush().unwrap();
}

pub fn show_goodbye() {
    println!("Thanks for playing!");
}

pub fn show_victory(score: u32) {
    println!("Congratulations! You won with a score of {}", score);
}

pub fn show_game_over(score: u32) {
    println!("Game Over! Final score: {}", score);
}

pub fn show_error(msg: &str) {
    println!("Error: {}", msg);
}

pub fn render_game(game: &Game) {
    println!("{}", game);
}

pub fn prompt_continue() -> GameResult<bool> {
    print!("Continue playing? (y/n): ");
    io::stdout().flush()?;
    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line)?;
    Ok(line.trim().to_ascii_lowercase().starts_with('y'))
}

// ============================================================================
// MAIN (main.rs)
// ============================================================================

fn main() -> GameResult<()> {
    let mut game = Game::new();

    // Display welcome message
    show_welcome();

    loop {
        // 1. Display current board state
        render_game(&game);

        // 2. Check game state
        match game.state() {
            GameState::Won => {
                show_victory(game.score());
                if !prompt_continue()? {
                    break;
                }
                // Allow continuing after winning
            }
            GameState::GameOver => {
                show_game_over(game.score());
                break;
            }
            GameState::Playing => {
                // Continue normal flow
            }
        }

        // 3. Get user input
        show_prompt();
        let command = read_command()?;

        // 4. Process command
        match command {
            Command::Quit => {
                show_goodbye();
                break;
            }
            Command::Move(direction) => match game.make_move(direction) {
                Ok(()) => {
                    // Move successful, loop continues
                }
                Err(GameError::InvalidMove(_)) => {
                    show_error("Invalid move! Try another direction.");
                    // Don't exit, just show error and continue
                }
                Err(e) => {
                    // Unexpected error
                    return Err(e);
                }
            },
        }
    }

    Ok(())
}
