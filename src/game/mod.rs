pub mod board;
pub mod direction;
pub mod tile;

use crate::error::{GameError, Result};
pub use board::Board;
pub use direction::Direction;
pub use tile::Tile;
use rand::Rng;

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

/// Main game engine and state manager
#[derive(Debug, Clone)]
pub struct Game {
    /// Current board configuration (public for display reading)
    pub board: Board,

    /// Current game state (Active/Won/GameOver) - PRIVATE
    state: GameState,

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
        // add_random_tile() handles errors internally; ignore results during init
        let _ = game.add_random_tile();
        let _ = game.add_random_tile();
        game
    }

    /// Get current game state (GETTER METHOD)
    pub fn state(&self) -> GameState {
        self.state
    }

    /// Set game state (primarily for testing)
    #[allow(dead_code)]
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Add a random tile (2 or 4) to an empty cell
    /// Returns error if board is full
    pub fn add_random_tile(&mut self) -> Result<()> {
        let empty_cells = self.board.empty_cells();

        if empty_cells.is_empty() {
            return Err(GameError::InvalidBoardState {
                reason: "Board is full, cannot add tile".to_string(),
            });
        }

        let mut rng = rand::thread_rng();

        // Pick random empty cell
        let idx = rng.gen_range(0..empty_cells.len());
        let (row, col) = empty_cells[idx];

        // 90% chance of 2, 10% chance of 4
        let value = if rng.gen_bool(0.9) { 2 } else { 4 };
        let tile = Tile::new(value).ok_or_else(|| GameError::InvalidBoardState {
            reason: "Invalid tile value generated".to_string(),
        })?;

        self.board.add_tile(row, col, tile)?;
        Ok(())
    }

    /// Process a player move in given direction
    /// Returns error if move is invalid (no change)
    pub fn make_move(&mut self, direction: Direction) -> Result<()> {
        if self.state != GameState::Active {
            return Err(GameError::InvalidMove {
                reason: format!("Game is not active: {:?}", self.state),
            });
        }

        // Capture merged values from slide()
        let (changed, merged_values) = self.board.slide(direction);

        if !changed {
            return Err(GameError::NoValidMoves {
                reason: "Board unchanged by move".to_string(),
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

    /// Check for win/loss conditions and update state
    pub fn update_state(&mut self) {
        if self.has_won() {
            self.state = GameState::Won;
        } else if self.is_game_over() {
            self.state = GameState::GameOver;
        }
    }

    /// Check if any tile equals 2048
    pub fn has_won(&self) -> bool {
        self.board
            .tiles
            .iter()
            .any(|&t| t == Some(Tile(2048)))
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
            let (changed, _) = test_board.slide(*direction);
            if changed {
                return true;
            }
        }
        false
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_initialization() {
        let game = Game::new();
        assert_eq!(game.state(), GameState::Active);
        assert_eq!(game.score, 0);
        assert_eq!(game.moves, 0);
        assert_eq!(game.board.empty_cells().len(), 14);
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
                    assert!(value == 2 || value == 4, "Unexpected tile value: {}", value);
                }
            }
        }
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

        game.set_state(GameState::GameOver);

        match game.make_move(Direction::Left) {
            Err(GameError::InvalidMove { reason }) => {
                assert!(!reason.is_empty());
            }
            _ => panic!("Expected InvalidMove error"),
        }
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
    fn test_score_accumulation() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board.add_tile(0, 0, Tile(2)).unwrap();
        game.board.add_tile(0, 1, Tile(2)).unwrap();
        game.score = 0;

        let (_, merged) = game.board.slide(Direction::Left);
        game.score = merged.iter().sum();

        assert_eq!(game.score, 4);
    }
}
