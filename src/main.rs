use rust_2048::{read_command, Board, Command, GameError, GameState};

fn main() -> Result<(), GameError> {
    let mut board = Board::default();

    println!("Welcome to 2048!");
    println!("Use w/a/s/d to move tiles, q to quit.");
    println!("Combine tiles to reach 2048!");
    println!();

    loop {
        // Display current board
        println!("{}", board);
        println!();

        // Check game state
        match board.state() {
            GameState::Won => {
                println!("Congratulations! You reached 2048!");
                println!("You can continue playing or press q to quit.");
            }
            GameState::GameOver => {
                println!("Game Over! No more valid moves.");
                println!("Final score: {}", board.score());
                break;
            }
            GameState::Playing => {}
        }

        // Read and process command
        match read_command() {
            Ok(Command::Quit) => {
                println!();
                println!("Thanks for playing!");
                println!("Final score: {}", board.score());
                break;
            }
            Ok(Command::Move(direction)) => {
                if let Err(e) = board.make_move(direction) {
                    println!("{}", e);
                }
            }
            Err(e) => {
                println!("{}", e);
            }
        }
        println!();
    }

    Ok(())
}
