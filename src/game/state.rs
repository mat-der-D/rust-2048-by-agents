/// Represents the current state of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// Game is in progress
    Playing,
    /// Player reached 2048 (can continue playing)
    Won,
    /// No valid moves remaining
    GameOver,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_state_clone() {
        let state = GameState::Playing;
        let cloned = state.clone();
        assert_eq!(state, cloned);
    }

    #[test]
    fn test_game_state_debug() {
        assert_eq!(format!("{:?}", GameState::Playing), "Playing");
        assert_eq!(format!("{:?}", GameState::Won), "Won");
        assert_eq!(format!("{:?}", GameState::GameOver), "GameOver");
    }

    #[test]
    fn test_game_state_equality() {
        assert_eq!(GameState::Playing, GameState::Playing);
        assert_ne!(GameState::Playing, GameState::Won);
        assert_ne!(GameState::Won, GameState::GameOver);
    }
}
