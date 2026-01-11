use rand::Rng;
use std::fmt;
use std::io::{self, Write};

const GRID_SIZE: usize = 4;
const WIN_VALUE: u32 = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    InvalidInput(String),
    NoValidMove,
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            GameError::NoValidMove => write!(f, "No valid move in that direction"),
        }
    }
}

impl std::error::Error for GameError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct Game {
    grid: [[u32; GRID_SIZE]; GRID_SIZE],
    score: u32,
    state: GameState,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Game {
            grid: [[0; GRID_SIZE]; GRID_SIZE],
            score: 0,
            state: GameState::Playing,
        };
        game.spawn_tile();
        game.spawn_tile();
        game
    }

    #[cfg(test)]
    pub fn from_grid(grid: [[u32; GRID_SIZE]; GRID_SIZE]) -> Self {
        Game {
            grid,
            score: 0,
            state: GameState::Playing,
        }
    }

    pub fn grid(&self) -> &[[u32; GRID_SIZE]; GRID_SIZE] {
        &self.grid
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn spawn_tile(&mut self) -> bool {
        let empty_cells: Vec<(usize, usize)> = (0..GRID_SIZE)
            .flat_map(|row| (0..GRID_SIZE).map(move |col| (row, col)))
            .filter(|&(row, col)| self.grid[row][col] == 0)
            .collect();

        if empty_cells.is_empty() {
            return false;
        }

        let mut rng = rand::thread_rng();
        let (row, col) = empty_cells[rng.gen_range(0..empty_cells.len())];
        self.grid[row][col] = if rng.gen_bool(0.9) { 2 } else { 4 };
        true
    }

    #[cfg(test)]
    pub fn spawn_tile_at(&mut self, row: usize, col: usize, value: u32) {
        self.grid[row][col] = value;
    }

    fn slide_row_left(row: &[u32; GRID_SIZE]) -> ([u32; GRID_SIZE], u32, bool) {
        let mut new_row = [0u32; GRID_SIZE];
        let mut score = 0u32;
        let mut pos = 0;
        let mut changed = false;

        // Collect non-zero values
        let non_zero: Vec<u32> = row.iter().copied().filter(|&x| x != 0).collect();

        let mut i = 0;
        while i < non_zero.len() {
            if i + 1 < non_zero.len() && non_zero[i] == non_zero[i + 1] {
                // Merge
                let merged = non_zero[i] * 2;
                new_row[pos] = merged;
                score += merged;
                i += 2;
            } else {
                new_row[pos] = non_zero[i];
                i += 1;
            }
            pos += 1;
        }

        // Check if anything changed
        for j in 0..GRID_SIZE {
            if new_row[j] != row[j] {
                changed = true;
                break;
            }
        }

        (new_row, score, changed)
    }

    fn slide_row_right(row: &[u32; GRID_SIZE]) -> ([u32; GRID_SIZE], u32, bool) {
        // Reverse, slide left, reverse back
        let mut reversed = *row;
        reversed.reverse();
        let (mut result, score, changed) = Self::slide_row_left(&reversed);
        result.reverse();
        (result, score, changed)
    }

    pub fn slide(&mut self, direction: Direction) -> Result<(), GameError> {
        if self.state != GameState::Playing {
            return Err(GameError::NoValidMove);
        }

        let mut any_changed = false;
        let mut total_score = 0u32;

        match direction {
            Direction::Left => {
                for row in 0..GRID_SIZE {
                    let (new_row, score, changed) = Self::slide_row_left(&self.grid[row]);
                    self.grid[row] = new_row;
                    total_score += score;
                    any_changed |= changed;
                }
            }
            Direction::Right => {
                for row in 0..GRID_SIZE {
                    let (new_row, score, changed) = Self::slide_row_right(&self.grid[row]);
                    self.grid[row] = new_row;
                    total_score += score;
                    any_changed |= changed;
                }
            }
            Direction::Up => {
                for col in 0..GRID_SIZE {
                    let column: [u32; GRID_SIZE] =
                        std::array::from_fn(|row| self.grid[row][col]);
                    let (new_col, score, changed) = Self::slide_row_left(&column);
                    for (row, &value) in new_col.iter().enumerate() {
                        self.grid[row][col] = value;
                    }
                    total_score += score;
                    any_changed |= changed;
                }
            }
            Direction::Down => {
                for col in 0..GRID_SIZE {
                    let column: [u32; GRID_SIZE] =
                        std::array::from_fn(|row| self.grid[row][col]);
                    let (new_col, score, changed) = Self::slide_row_right(&column);
                    for (row, &value) in new_col.iter().enumerate() {
                        self.grid[row][col] = value;
                    }
                    total_score += score;
                    any_changed |= changed;
                }
            }
        }

        if !any_changed {
            return Err(GameError::NoValidMove);
        }

        self.score += total_score;
        self.spawn_tile();
        self.update_state();
        Ok(())
    }

    fn update_state(&mut self) {
        // Check for win
        for row in &self.grid {
            for &cell in row {
                if cell >= WIN_VALUE {
                    self.state = GameState::Won;
                    return;
                }
            }
        }

        // Check for game over
        if self.is_game_over() {
            self.state = GameState::Lost;
        }
    }

    pub fn is_game_over(&self) -> bool {
        // Check for empty cells
        for row in &self.grid {
            for &cell in row {
                if cell == 0 {
                    return false;
                }
            }
        }

        // Check for possible horizontal merges
        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE - 1 {
                if self.grid[row][col] == self.grid[row][col + 1] {
                    return false;
                }
            }
        }

        // Check for possible vertical merges
        for row in 0..GRID_SIZE - 1 {
            for col in 0..GRID_SIZE {
                if self.grid[row][col] == self.grid[row + 1][col] {
                    return false;
                }
            }
        }

        true
    }

    pub fn can_move(&self, direction: Direction) -> bool {
        let mut test_game = self.clone();
        test_game.state = GameState::Playing;

        match direction {
            Direction::Left => {
                for row in 0..GRID_SIZE {
                    let (_, _, changed) = Self::slide_row_left(&test_game.grid[row]);
                    if changed {
                        return true;
                    }
                }
            }
            Direction::Right => {
                for row in 0..GRID_SIZE {
                    let (_, _, changed) = Self::slide_row_right(&test_game.grid[row]);
                    if changed {
                        return true;
                    }
                }
            }
            Direction::Up => {
                for col in 0..GRID_SIZE {
                    let column: [u32; GRID_SIZE] =
                        std::array::from_fn(|row| test_game.grid[row][col]);
                    let (_, _, changed) = Self::slide_row_left(&column);
                    if changed {
                        return true;
                    }
                }
            }
            Direction::Down => {
                for col in 0..GRID_SIZE {
                    let column: [u32; GRID_SIZE] =
                        std::array::from_fn(|row| test_game.grid[row][col]);
                    let (_, _, changed) = Self::slide_row_right(&column);
                    if changed {
                        return true;
                    }
                }
            }
        }
        false
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cell_width = 7;
        let horizontal_line = format!("+{}+", vec!["-".repeat(cell_width); GRID_SIZE].join("+"));

        writeln!(f, "\nScore: {}", self.score)?;
        writeln!(f, "{}", horizontal_line)?;

        for row in &self.grid {
            write!(f, "|")?;
            for &cell in row {
                if cell == 0 {
                    write!(f, "{:^width$}|", ".", width = cell_width)?;
                } else {
                    write!(f, "{:^width$}|", cell, width = cell_width)?;
                }
            }
            writeln!(f)?;
            writeln!(f, "{}", horizontal_line)?;
        }

        match self.state {
            GameState::Won => writeln!(f, "Congratulations! You won!")?,
            GameState::Lost => writeln!(f, "Game Over!")?,
            GameState::Playing => {}
        }

        Ok(())
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_input(input: &str) -> Result<Option<Direction>, GameError> {
    let trimmed = input.trim().to_lowercase();
    match trimmed.as_str() {
        "w" => Ok(Some(Direction::Up)),
        "s" => Ok(Some(Direction::Down)),
        "a" => Ok(Some(Direction::Left)),
        "d" => Ok(Some(Direction::Right)),
        "q" => Ok(None),
        "" => Err(GameError::InvalidInput("Empty input".to_string())),
        _ => Err(GameError::InvalidInput(format!(
            "Unknown command '{}'. Use w/a/s/d to move, q to quit.",
            trimmed
        ))),
    }
}

fn run_game() -> io::Result<()> {
    let mut game = Game::new();

    println!("=== 2048 ===");
    println!("Controls: w(up), a(left), s(down), d(right), q(quit)");
    println!("{}", game);

    loop {
        print!("Enter move: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        match parse_input(&input) {
            Ok(Some(direction)) => match game.slide(direction) {
                Ok(()) => {
                    println!("{}", game);
                    if game.state() != GameState::Playing {
                        break;
                    }
                }
                Err(e) => println!("{}", e),
            },
            Ok(None) => {
                println!("Goodbye!");
                break;
            }
            Err(e) => println!("{}", e),
        }
    }

    println!("Final Score: {}", game.score());
    Ok(())
}

fn main() {
    if let Err(e) = run_game() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game_has_two_tiles() {
        let game = Game::new();
        let tile_count: usize = game
            .grid()
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&cell| cell != 0)
            .count();
        assert_eq!(tile_count, 2);
    }

    #[test]
    fn test_slide_left_simple() {
        let mut game = Game::from_grid([
            [0, 0, 0, 2],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.grid()[0][0], 2);
    }

    #[test]
    fn test_slide_right_simple() {
        let mut game = Game::from_grid([
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Right);
        assert_eq!(game.grid()[0][3], 2);
    }

    #[test]
    fn test_slide_up_simple() {
        let mut game = Game::from_grid([
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [2, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Up);
        assert_eq!(game.grid()[0][0], 2);
    }

    #[test]
    fn test_slide_down_simple() {
        let mut game = Game::from_grid([
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Down);
        assert_eq!(game.grid()[3][0], 2);
    }

    #[test]
    fn test_merge_left() {
        let mut game = Game::from_grid([
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.grid()[0][0], 4);
        assert_eq!(game.score(), 4);
    }

    #[test]
    fn test_merge_right() {
        let mut game = Game::from_grid([
            [0, 0, 2, 2],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Right);
        assert_eq!(game.grid()[0][3], 4);
        assert_eq!(game.score(), 4);
    }

    #[test]
    fn test_merge_up() {
        let mut game = Game::from_grid([
            [2, 0, 0, 0],
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Up);
        assert_eq!(game.grid()[0][0], 4);
        assert_eq!(game.score(), 4);
    }

    #[test]
    fn test_merge_down() {
        let mut game = Game::from_grid([
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [2, 0, 0, 0],
            [2, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Down);
        assert_eq!(game.grid()[3][0], 4);
        assert_eq!(game.score(), 4);
    }

    #[test]
    fn test_multiple_merges_in_row() {
        let mut game = Game::from_grid([
            [2, 2, 2, 2],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.grid()[0][0], 4);
        assert_eq!(game.grid()[0][1], 4);
        assert_eq!(game.score(), 8);
    }

    #[test]
    fn test_no_merge_different_values() {
        let mut game = Game::from_grid([
            [2, 4, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.grid()[0][0], 2);
        assert_eq!(game.grid()[0][1], 4);
    }

    #[test]
    fn test_no_valid_move_error() {
        let mut game = Game::from_grid([
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let result = game.slide(Direction::Left);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), GameError::NoValidMove);
    }

    #[test]
    fn test_game_over_detection_full_grid_no_moves() {
        let game = Game::from_grid([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        assert!(game.is_game_over());
    }

    #[test]
    fn test_game_not_over_with_empty_cell() {
        let game = Game::from_grid([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 0],
        ]);
        assert!(!game.is_game_over());
    }

    #[test]
    fn test_game_not_over_with_possible_merge() {
        let game = Game::from_grid([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 4],
        ]);
        assert!(!game.is_game_over());
    }

    #[test]
    fn test_parse_input_valid() {
        assert_eq!(parse_input("w").unwrap(), Some(Direction::Up));
        assert_eq!(parse_input("W").unwrap(), Some(Direction::Up));
        assert_eq!(parse_input("a").unwrap(), Some(Direction::Left));
        assert_eq!(parse_input("s").unwrap(), Some(Direction::Down));
        assert_eq!(parse_input("d").unwrap(), Some(Direction::Right));
        assert_eq!(parse_input("q").unwrap(), None);
    }

    #[test]
    fn test_parse_input_invalid() {
        assert!(parse_input("x").is_err());
        assert!(parse_input("").is_err());
        assert!(parse_input("wa").is_err());
    }

    #[test]
    fn test_spawn_tile_values() {
        // Test that spawn_tile creates 2 or 4
        let mut game = Game::from_grid([[0; 4]; 4]);
        game.spawn_tile();

        let tile_value = game
            .grid()
            .iter()
            .flat_map(|row| row.iter())
            .find(|&&cell| cell != 0)
            .copied()
            .unwrap();

        assert!(tile_value == 2 || tile_value == 4);
    }

    #[test]
    fn test_spawn_tile_full_grid() {
        let mut game = Game::from_grid([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ]);
        assert!(!game.spawn_tile());
    }

    #[test]
    fn test_score_accumulates() {
        let mut game = Game::from_grid([
            [2, 2, 2, 2],
            [2, 2, 2, 2],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.score(), 16); // Two merges of 2+2=4 per row, 2 rows = 16

        // Reset for another merge
        game = Game::from_grid([
            [4, 4, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.score(), 8);
    }

    #[test]
    fn test_complex_slide() {
        let mut game = Game::from_grid([
            [2, 0, 2, 4],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.grid()[0][0], 4);
        assert_eq!(game.grid()[0][1], 4);
        assert_eq!(game.score(), 4);
    }

    #[test]
    fn test_can_move() {
        let game = Game::from_grid([
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        assert!(!game.can_move(Direction::Left));
        assert!(!game.can_move(Direction::Up));
        assert!(game.can_move(Direction::Right));
        assert!(game.can_move(Direction::Down));
    }

    #[test]
    fn test_display() {
        let game = Game::from_grid([
            [2, 4, 8, 16],
            [32, 64, 128, 256],
            [512, 1024, 2048, 4096],
            [0, 0, 0, 0],
        ]);
        let display = format!("{}", game);
        assert!(display.contains("2"));
        assert!(display.contains("4096"));
        assert!(display.contains("."));
        assert!(display.contains("Score:"));
    }

    #[test]
    fn test_slide_preserves_order() {
        let mut game = Game::from_grid([
            [2, 4, 8, 16],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let result = game.slide(Direction::Left);
        // No change should occur since tiles are already against the wall
        assert!(result.is_err());
    }

    #[test]
    fn test_chain_merge_left() {
        // Test that [2, 2, 4, 0] becomes [4, 4, 0, 0] not [8, 0, 0, 0]
        let mut game = Game::from_grid([
            [2, 2, 4, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ]);
        let _ = game.slide(Direction::Left);
        assert_eq!(game.grid()[0][0], 4);
        assert_eq!(game.grid()[0][1], 4);
    }

    #[test]
    fn test_error_display() {
        let err1 = GameError::InvalidInput("test".to_string());
        assert!(format!("{}", err1).contains("Invalid input"));

        let err2 = GameError::NoValidMove;
        assert!(format!("{}", err2).contains("No valid move"));
    }
}
