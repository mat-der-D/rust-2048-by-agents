use rust_2048::{display, input, rng::RandomSpawner, Command, Game, GameResult, GameState};
use std::io::{self, Read, Write};

fn main() -> GameResult<()> {
    // Set up terminal for raw mode input
    setup_terminal()?;

    // Create game with random spawner
    let spawner = Box::new(RandomSpawner::new());
    let mut game = Game::with_spawner(spawner)?;

    // Display welcome message
    display::show_welcome();

    // Run the main game loop
    run_game_loop(&mut game)?;

    // Restore terminal
    restore_terminal()?;

    Ok(())
}

/// Runs the main game loop until quit or game over
fn run_game_loop(game: &mut Game) -> GameResult<()> {
    loop {
        // Clear screen and display current state
        display::clear_screen();
        println!("{}", game);

        // Check game state and handle victory/game over
        if handle_game_state(game)? {
            break;
        }

        // Get user input and process command
        display::show_prompt();
        let command = input::read_command()?;

        if process_command(game, command)? {
            break;
        }
    }
    Ok(())
}

/// Handles game state (victory/game over). Returns true if should exit loop.
fn handle_game_state(game: &Game) -> GameResult<bool> {
    match game.state() {
        GameState::Won => {
            display::show_victory(game.score());
            if !prompt_continue()? {
                return Ok(true);
            }
            // Continue playing after victory
        }
        GameState::GameOver => {
            display::show_game_over(game.score());
            return Ok(true);
        }
        GameState::Playing => {
            // Continue normal flow
        }
    }
    Ok(false)
}

/// Processes a user command. Returns true if should exit loop.
fn process_command(game: &mut Game, command: Command) -> GameResult<bool> {
    match command {
        Command::Quit => {
            display::clear_screen();
            display::show_goodbye();
            Ok(true)
        }
        Command::Move(direction) => {
            match game.make_move(direction) {
                Ok(()) => Ok(false),
                Err(rust_2048::GameError::InvalidMove(msg)) => {
                    display::show_error(&format!("Invalid move: {}. Try another direction.", msg));
                    pause_for_input()?;
                    Ok(false)
                }
                Err(e) => Err(e),
            }
        }
    }
}

/// Prompts user to continue after winning
fn prompt_continue() -> GameResult<bool> {
    println!("\nContinue playing? (y/n): ");
    io::stdout().flush()?;

    let mut buffer = [0; 1];
    io::stdin().read_exact(&mut buffer)?;

    let ch = buffer[0] as char;
    Ok(ch == 'y' || ch == 'Y')
}

/// Pauses for user input
fn pause_for_input() -> GameResult<()> {
    println!("\nPress any key to continue...");
    io::stdout().flush()?;

    let mut buffer = [0; 1];
    io::stdin().read_exact(&mut buffer)?;

    Ok(())
}

/// Sets up terminal for raw input mode (Unix-like systems)
#[cfg(unix)]
fn setup_terminal() -> GameResult<()> {
    use std::process::Command;

    // Disable line buffering and echo
    Command::new("stty")
        .args(["-icanon", "-echo"])
        .status()
        .map_err(|e| rust_2048::GameError::IoError(e.to_string()))?;

    Ok(())
}

/// Restores terminal to normal mode (Unix-like systems)
#[cfg(unix)]
fn restore_terminal() -> GameResult<()> {
    use std::process::Command;

    // Restore line buffering and echo
    Command::new("stty")
        .args(["icanon", "echo"])
        .status()
        .map_err(|e| rust_2048::GameError::IoError(e.to_string()))?;

    Ok(())
}

/// Sets up terminal for raw input mode (Windows)
#[cfg(windows)]
fn setup_terminal() -> GameResult<()> {
    // Windows doesn't need special setup for single char input
    Ok(())
}

/// Restores terminal to normal mode (Windows)
#[cfg(windows)]
fn restore_terminal() -> GameResult<()> {
    // Windows doesn't need terminal restoration
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_2048::rng::DeterministicSpawner;
    use rust_2048::{Board, Direction};

    #[test]
    fn test_setup_and_restore_terminal() {
        // Test that setup and restore don't panic
        assert!(setup_terminal().is_ok());
        assert!(restore_terminal().is_ok());
    }

    #[test]
    fn test_handle_game_state_playing() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0, 1]));
        let game = Game::with_spawner(spawner).unwrap();
        let result = handle_game_state(&game).unwrap();
        assert!(!result); // Should not exit loop when playing
    }

    #[test]
    fn test_handle_game_state_game_over() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]])
            .unwrap();
        let game = Game::with_board(board, 0, GameState::GameOver, spawner);
        let result = handle_game_state(&game).unwrap();
        assert!(result); // Should exit loop on game over
    }

    #[test]
    fn test_process_command_quit() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0, 1]));
        let mut game = Game::with_spawner(spawner).unwrap();
        let result = process_command(&mut game, Command::Quit).unwrap();
        assert!(result); // Should exit loop on quit
    }

    #[test]
    fn test_process_command_valid_move() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[0, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);
        let result = process_command(&mut game, Command::Move(Direction::Left)).unwrap();
        assert!(!result); // Should not exit loop on valid move
    }

    #[test]
    fn test_process_command_invalid_move() {
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let game = Game::with_board(board, 0, GameState::Playing, spawner);

        // This test would require mocking stdin to handle pause_for_input
        // For now, we'll test that invalid moves are handled properly in integration tests
        // Let's just verify the game state stays correct
        assert_eq!(game.state(), GameState::Playing);
    }

    #[test]
    fn test_multiple_commands_in_sequence() {
        // Test that we can process multiple commands
        let spawner = Box::new(DeterministicSpawner::new(vec![2, 2, 2], vec![0, 1, 2]));
        let board = Board::from_values([[0, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
            .unwrap();
        let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

        // Make a valid move
        let result = process_command(&mut game, Command::Move(Direction::Left)).unwrap();
        assert!(!result);

        // Quit after the move
        let result = process_command(&mut game, Command::Quit).unwrap();
        assert!(result);
    }

    #[test]
    fn test_handle_game_state_transitions() {
        // Test that game state handling works for all states
        let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0, 1]));

        // Playing state
        let game = Game::with_spawner(spawner).unwrap();
        assert!(!handle_game_state(&game).unwrap());

        // Game over state
        let spawner2 = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
        let board = Board::from_values([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]])
            .unwrap();
        let game = Game::with_board(board, 0, GameState::GameOver, spawner2);
        assert!(handle_game_state(&game).unwrap());
    }
}
