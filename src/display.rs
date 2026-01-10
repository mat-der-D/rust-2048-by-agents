use crate::game::{Board, Game, GameState};

/// Displays the game board and status
pub struct BoardDisplay;

impl BoardDisplay {
    /// Render current game state to string
    pub fn render(game: &Game) -> String {
        let mut output = String::new();

        // Header with score and move count
        output.push_str(&format!("Score: {}  Moves: {}\n\n", game.score, game.moves));

        // Render board with dynamic cell width
        let cell_width = Self::calculate_cell_width(&game.board);
        output.push_str(&Self::render_board(&game.board, cell_width));

        // Status message
        match game.state() {
            GameState::Active => output.push_str("Use w/a/s/d to move, q to quit\n"),
            GameState::Won => output.push_str("Congratulations! You've reached 2048!\n"),
            GameState::GameOver => output.push_str("Game Over! No more valid moves.\n"),
        }

        output
    }

    /// Calculate cell width based on largest tile value
    fn calculate_cell_width(board: &Board) -> usize {
        let max_digits = (0..16)
            .filter_map(|idx| {
                let row = idx / 4;
                let col = idx % 4;
                board.get(row, col).map(|tile| tile.value().to_string().len())
            })
            .max()
            .unwrap_or(1);
        max_digits.max(3) + 2 // Minimum 3 chars + 2 padding
    }

    /// Render board grid with ASCII
    fn render_board(board: &Board, cell_width: usize) -> String {
        let mut output = String::new();
        let total_width = cell_width * 4 + 5; // 4 cells + 5 borders

        // Top border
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Tile;

    #[test]
    fn test_render_empty_board() {
        let game = Game::new();
        let display = BoardDisplay::render(&game);

        assert!(display.contains("Score:"));
        assert!(display.contains("Moves:"));
        assert!(display.contains("w/a/s/d"));
    }

    #[test]
    fn test_render_includes_tiles() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board.add_tile(0, 0, Tile::new(2).unwrap()).unwrap();
        game.board.add_tile(0, 1, Tile::new(4).unwrap()).unwrap();

        let display = BoardDisplay::render(&game);
        assert!(display.contains("2"));
        assert!(display.contains("4"));
    }

    #[test]
    fn test_render_win_condition() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board.add_tile(0, 0, Tile::new(2048).unwrap()).unwrap();
        game.set_state(GameState::Won);

        let display = BoardDisplay::render(&game);
        assert!(display.contains("Congratulations"));
    }

    #[test]
    fn test_render_game_over() {
        let mut game = Game::new();
        game.board = Board::new();
        game.set_state(GameState::GameOver);

        let display = BoardDisplay::render(&game);
        assert!(display.contains("Game Over"));
    }

    #[test]
    fn test_render_large_numbers() {
        let mut game = Game::new();
        game.board = Board::new();
        game.board
            .add_tile(0, 0, Tile::new(2048).unwrap())
            .unwrap();
        game.board
            .add_tile(0, 1, Tile::new(4096).unwrap())
            .unwrap();

        let display = BoardDisplay::render(&game);
        assert!(display.contains("2048"));
        assert!(display.contains("4096"));
    }

    #[test]
    fn test_render_score_display() {
        let mut game = Game::new();
        game.score = 100;

        let display = BoardDisplay::render(&game);
        assert!(display.contains("Score: 100"));
    }
}
