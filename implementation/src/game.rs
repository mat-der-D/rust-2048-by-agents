use crate::board::Board;
use crate::error::{GameError, GameResult};
use crate::rng::TileSpawner;

/// Direction for tile movement
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn as_str(&self) -> &str {
        match self {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Left => "left",
            Direction::Right => "right",
        }
    }
}

/// Game state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Won,
    GameOver,
}

/// Game controller and state manager
pub struct Game {
    board: Board,
    score: u64,
    state: GameState,
    spawner: Box<dyn TileSpawner>,
}

impl Game {
    /// Creates a new game with the given spawner
    pub fn with_spawner(mut spawner: Box<dyn TileSpawner>) -> GameResult<Self> {
        let mut board = Board::new();

        // Spawn two initial tiles
        board.spawn_random_tile(spawner.as_mut())?;
        board.spawn_random_tile(spawner.as_mut())?;

        Ok(Self {
            board,
            score: 0,
            state: GameState::Playing,
            spawner,
        })
    }

    /// Resets the game to initial state
    pub fn reset(&mut self) -> GameResult<()> {
        self.board = Board::new();
        self.score = 0;
        self.state = GameState::Playing;

        // Spawn two initial tiles
        self.board.spawn_random_tile(self.spawner.as_mut())?;
        self.board.spawn_random_tile(self.spawner.as_mut())?;

        Ok(())
    }

    /// Makes a move in the specified direction
    pub fn make_move(&mut self, direction: Direction) -> GameResult<()> {
        if self.state == GameState::GameOver {
            return Err(GameError::InvalidMove("Game is over".to_string()));
        }

        // Execute the slide
        let (changed, score_gained) = match direction {
            Direction::Up => self.board.slide_up()?,
            Direction::Down => self.board.slide_down()?,
            Direction::Left => self.board.slide_left()?,
            Direction::Right => self.board.slide_right()?,
        };

        // If board didn't change, move is invalid
        if !changed {
            return Err(GameError::InvalidMove(direction.as_str().to_string()));
        }

        // Update score
        self.score += score_gained as u64;

        // Spawn new tile
        self.board.spawn_random_tile(self.spawner.as_mut())?;

        // Check for victory
        self.check_victory();

        // Check for game over
        self.check_game_over();

        Ok(())
    }

    /// Returns current score
    pub fn score(&self) -> u64 {
        self.score
    }

    /// Returns current game state
    pub fn state(&self) -> GameState {
        self.state
    }

    /// Returns reference to the board
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Checks if player has won (reached 2048)
    fn check_victory(&mut self) {
        if self.state != GameState::Won && self.board.max_tile() >= 2048 {
            self.state = GameState::Won;
        }
    }

    /// Checks if game is over (no valid moves)
    fn check_game_over(&mut self) {
        if self.state != GameState::GameOver && !self.board.has_valid_moves() {
            self.state = GameState::GameOver;
        }
    }

    /// Creates a game with a specific board state (for testing)
    #[doc(hidden)]
    pub fn with_board(board: Board, score: u64, state: GameState, spawner: Box<dyn TileSpawner>) -> Self {
        Self {
            board,
            score,
            state,
            spawner,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::DeterministicSpawner;

    fn create_test_game() -> Game {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0, 1]));
        Game::with_spawner(spawner).unwrap()
    }

    #[test]
    fn test_new_game() {
        let game = create_test_game();
        assert_eq!(game.score(), 0);
        assert_eq!(game.state(), GameState::Playing);
        // Should have 2 tiles spawned initially
        assert_eq!(game.board().empty_cells().len(), 14);
    }

    #[test]
    fn test_make_move_success() {
        // Create a board with a guaranteed valid move
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[0, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

        let initial_empty = game.board().empty_cells().len();

        // Move left should work
        game.make_move(Direction::Left).unwrap();

        // After a valid move, should have one less empty cell (spawned new tile)
        assert_eq!(game.board().empty_cells().len(), initial_empty - 1);
    }

    #[test]
    fn test_score_accumulation() {
        // Create a board with mergeable tiles
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

        game.make_move(Direction::Left).unwrap();
        assert_eq!(game.score(), 4); // Merged 2+2=4
    }

    #[test]
    fn test_invalid_move() {
        // Create a board where left move does nothing
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

        let result = game.make_move(Direction::Left);
        assert!(result.is_err());
        assert_eq!(game.board().empty_cells().len(), 15); // No new tile spawned
    }

    #[test]
    fn test_victory_detection() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[1024, 1024, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

        game.make_move(Direction::Left).unwrap();
        assert_eq!(game.state(), GameState::Won);
    }

    #[test]
    fn test_game_over_detection() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

        // This board has no valid moves
        assert!(!game.board().has_valid_moves());

        // Manually trigger check
        game.check_game_over();
        assert_eq!(game.state(), GameState::GameOver);
    }

    #[test]
    fn test_reset() {
        let mut game = create_test_game();
        game.score = 100;
        game.state = GameState::Won;

        game.reset().unwrap();

        assert_eq!(game.score(), 0);
        assert_eq!(game.state(), GameState::Playing);
        assert_eq!(game.board().empty_cells().len(), 14); // 2 tiles spawned
    }

    #[test]
    fn test_direction_as_str() {
        assert_eq!(Direction::Up.as_str(), "up");
        assert_eq!(Direction::Down.as_str(), "down");
        assert_eq!(Direction::Left.as_str(), "left");
        assert_eq!(Direction::Right.as_str(), "right");
    }

    #[test]
    fn test_move_on_game_over() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::GameOver, spawner);

        // Trying to move when game is over should fail
        let result = game.make_move(Direction::Left);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), crate::error::GameError::InvalidMove(_)));
    }
}
