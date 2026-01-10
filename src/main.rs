mod error;
mod game;
mod input;
mod display;

use std::io::Write;
use game::Game;
use input::InputParser;
use display::BoardDisplay;

fn main() -> error::Result<()> {
    let mut game = Game::new();

    loop {
        println!("{}", BoardDisplay::render(&game));

        match InputParser::read_command()? {
            None => break, // EOF reached
            Some(command) => {
                match command {
                    input::Command::Quit => break,
                    input::Command::Move(direction) => {
                        match game.make_move(direction) {
                            Ok(()) => {}, // Move succeeded
                            Err(e) => {
                                // Show error but continue game
                                eprintln!("Error: {}", e);
                                // Give user chance to retry
                                let _ = std::io::stdout().flush();
                            }
                        }
                    }
                }
            }
        }

        // Check win/loss after each move
        match game.state() {
            game::GameState::Won | game::GameState::GameOver => break,
            game::GameState::Active => {}
        }
    }

    println!("Thanks for playing! Final Score: {}", game.score);
    Ok(())
}
