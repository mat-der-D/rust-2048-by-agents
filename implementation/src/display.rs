use crate::board::Board;
use crate::game::{Game, GameState};
use std::fmt;

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "+------+------+------+------+")?;
        for row in 0..4 {
            write!(f, "|")?;
            for col in 0..4 {
                // Safe to expect because row and col are bounded by loop (0..4)
                let value = self
                    .get(row, col)
                    .expect("row and col are within bounds")
                    .value();
                if value == 0 {
                    write!(f, "      |")?;
                } else {
                    write!(f, "{:>5} |", value)?;
                }
            }
            writeln!(f)?;
            writeln!(f, "+------+------+------+------+")?;
        }
        Ok(())
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "\n=== 2048 Game ===")?;
        writeln!(f, "Score: {}", self.score())?;
        writeln!(f)?;
        write!(f, "{}", self.board())?;

        match self.state() {
            GameState::Won => writeln!(f, "\nCONGRATULATIONS! You reached 2048!")?,
            GameState::GameOver => writeln!(f, "\nGAME OVER! No more moves available.")?,
            GameState::Playing => writeln!(f, "\nCommands: w(up) a(left) s(down) d(right) q(quit)")?,
        }

        Ok(())
    }
}

/// Shows the welcome message
pub fn show_welcome() {
    println!("\n╔════════════════════════════════════════╗");
    println!("║           Welcome to 2048!             ║");
    println!("╚════════════════════════════════════════╝");
    println!("\nGoal: Combine tiles to reach 2048!");
    println!("Controls:");
    println!("  w - Move up");
    println!("  a - Move left");
    println!("  s - Move down");
    println!("  d - Move right");
    println!("  q - Quit game");
    println!();
}

/// Shows the game over message
pub fn show_game_over(score: u64) {
    println!("\n╔════════════════════════════════════════╗");
    println!("║            GAME OVER!                  ║");
    println!("╚════════════════════════════════════════╝");
    println!("\nFinal Score: {}", score);
    println!("Thanks for playing!");
}

/// Shows the victory message
pub fn show_victory(score: u64) {
    println!("\n╔════════════════════════════════════════╗");
    println!("║         CONGRATULATIONS!               ║");
    println!("║        You reached 2048!               ║");
    println!("╚════════════════════════════════════════╝");
    println!("\nScore: {}", score);
    println!("You can continue playing to reach higher scores!");
}

/// Shows an error message
pub fn show_error(msg: &str) {
    println!("\n⚠ Error: {}", msg);
}

/// Shows the input prompt
pub fn show_prompt() {
    print!("\nYour move: ");
    use std::io::Write;
    // Ignore flush errors as they're not critical for UX
    let _ = std::io::stdout().flush();
}

/// Shows goodbye message
pub fn show_goodbye() {
    println!("\n╔════════════════════════════════════════╗");
    println!("║          Thanks for playing!           ║");
    println!("╚════════════════════════════════════════╝\n");
}

/// Clears the screen (platform-independent)
pub fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::DeterministicSpawner;

    #[test]
    fn test_board_display_empty() {
        let board = Board::new();
        let display = format!("{}", board);
        assert!(display.contains("+------+------+------+------+"));
        assert!(display.contains("|      |      |      |      |"));
    }

    #[test]
    fn test_board_display_with_tiles() {
        let board = Board::from_values([[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let display = format!("{}", board);
        assert!(display.contains("    2"));
        assert!(display.contains("    4"));
        assert!(display.contains("    8"));
        assert!(display.contains("   16"));
    }

    #[test]
    fn test_board_display_large_numbers() {
        let board =
            Board::from_values([[2048, 4096, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
                .unwrap();
        let display = format!("{}", board);
        assert!(display.contains(" 2048"));
        assert!(display.contains(" 4096"));
    }

    #[test]
    fn test_game_display_playing() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0, 1]));
        let game = Game::with_spawner(spawner).unwrap();
        let display = format!("{}", game);
        assert!(display.contains("2048 Game"));
        assert!(display.contains("Score: 0"));
        assert!(display.contains("Commands"));
    }

    #[test]
    fn test_game_display_won() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2048, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let game = Game::with_board(board, 2048, GameState::Won, spawner);
        let display = format!("{}", game);
        assert!(display.contains("CONGRATULATIONS"));
    }

    #[test]
    fn test_game_display_game_over() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]])
            .unwrap();
        let game = Game::with_board(board, 0, GameState::GameOver, spawner);
        let display = format!("{}", game);
        assert!(display.contains("GAME OVER"));
    }

    #[test]
    fn test_show_functions() {
        // These functions print to stdout, just make sure they don't panic
        show_welcome();
        show_game_over(100);
        show_victory(2048);
        show_error("test error");
        show_goodbye();
        clear_screen();
    }
}
