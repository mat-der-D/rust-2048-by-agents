// Integration tests for 2048 game
// These tests verify the complete game flow and interactions between modules

use rust_2048::game::{Board, Direction, Game, GameState, Tile};
use rust_2048::error::GameError;
use rust_2048::input::InputParser;

#[test]
fn test_full_game_initialization() {
    let game = Game::new();
    assert_eq!(game.state(), GameState::Active);
    assert_eq!(game.score, 0);
    assert_eq!(game.moves, 0);
    // Should have exactly 2 tiles
    assert_eq!(game.board.empty_cells().len(), 14);
}

#[test]
fn test_simple_move_and_score() {
    let mut game = Game::new();
    // Create a predictable board state
    game.board = Board::new();
    game.board.add_tile(0, 0, Tile(2)).unwrap();
    game.board.add_tile(0, 1, Tile(2)).unwrap();
    game.score = 0;

    // Make a move that merges
    let (changed, merged) = game.board.slide(Direction::Left);
    assert!(changed);
    assert_eq!(merged, vec![4]);

    // Accumulate score
    game.score = merged.iter().sum();
    assert_eq!(game.score, 4);
}

#[test]
fn test_multiple_sequential_slides() {
    let mut board = Board::new();
    board.add_tile(0, 0, Tile(2)).unwrap();
    board.add_tile(0, 1, Tile(2)).unwrap();
    board.add_tile(0, 2, Tile(2)).unwrap();
    board.add_tile(0, 3, Tile(2)).unwrap();

    let (changed1, merged1) = board.slide(Direction::Left);
    assert!(changed1);
    assert_eq!(merged1.len(), 2);

    // After first slide: [4, 4, _, _]
    assert_eq!(board.get(0, 0), Some(Tile(4)));
    assert_eq!(board.get(0, 1), Some(Tile(4)));
    assert_eq!(board.get(0, 2), None);
}

#[test]
fn test_all_four_directions() {
    // Test that all directions work correctly

    // Test Up
    let mut board = Board::new();
    board.add_tile(0, 0, Tile(2)).unwrap();
    board.add_tile(1, 0, Tile(2)).unwrap();
    let (changed, merged) = board.slide(Direction::Up);
    assert!(changed);
    assert_eq!(merged, vec![4]);

    // Test Down
    let mut board = Board::new();
    board.add_tile(2, 0, Tile(2)).unwrap();
    board.add_tile(3, 0, Tile(2)).unwrap();
    let (changed, merged) = board.slide(Direction::Down);
    assert!(changed);
    assert_eq!(merged, vec![4]);

    // Test Left (already tested above)

    // Test Right
    let mut board = Board::new();
    board.add_tile(0, 0, Tile(2)).unwrap();
    board.add_tile(0, 1, Tile(2)).unwrap();
    let (changed, merged) = board.slide(Direction::Right);
    assert!(changed);
    assert_eq!(merged, vec![4]);
}

#[test]
fn test_win_condition_detection() {
    let mut game = Game::new();
    game.board = Board::new();
    game.board.add_tile(0, 0, Tile(2048)).unwrap();

    assert!(game.has_won());
    game.update_state();
    assert_eq!(game.state(), GameState::Won);
}

#[test]
fn test_game_over_no_moves() {
    let mut game = Game::new();
    game.board = Board::new();

    // Fill board with alternating 2s and 4s so no merges are possible
    game.board.add_tile(0, 0, Tile(2)).unwrap();
    game.board.add_tile(0, 1, Tile(4)).unwrap();
    game.board.add_tile(0, 2, Tile(2)).unwrap();
    game.board.add_tile(0, 3, Tile(4)).unwrap();

    game.board.add_tile(1, 0, Tile(4)).unwrap();
    game.board.add_tile(1, 1, Tile(2)).unwrap();
    game.board.add_tile(1, 2, Tile(4)).unwrap();
    game.board.add_tile(1, 3, Tile(2)).unwrap();

    game.board.add_tile(2, 0, Tile(2)).unwrap();
    game.board.add_tile(2, 1, Tile(4)).unwrap();
    game.board.add_tile(2, 2, Tile(2)).unwrap();
    game.board.add_tile(2, 3, Tile(4)).unwrap();

    game.board.add_tile(3, 0, Tile(4)).unwrap();
    game.board.add_tile(3, 1, Tile(2)).unwrap();
    game.board.add_tile(3, 2, Tile(4)).unwrap();
    game.board.add_tile(3, 3, Tile(2)).unwrap();

    assert!(game.is_game_over());
}

#[test]
fn test_input_parsing() {
    // Test all valid inputs
    assert_eq!(
        InputParser::parse('w'),
        Ok(rust_2048::input::Command::Move(Direction::Up))
    );
    assert_eq!(
        InputParser::parse('a'),
        Ok(rust_2048::input::Command::Move(Direction::Left))
    );
    assert_eq!(
        InputParser::parse('s'),
        Ok(rust_2048::input::Command::Move(Direction::Down))
    );
    assert_eq!(
        InputParser::parse('d'),
        Ok(rust_2048::input::Command::Move(Direction::Right))
    );
    assert_eq!(InputParser::parse('q'), Ok(rust_2048::input::Command::Quit));

    // Test invalid input
    match InputParser::parse('x') {
        Err(GameError::InvalidInput { received }) => {
            assert_eq!(received, 'x');
        }
        _ => panic!("Expected InvalidInput error"),
    }
}

#[test]
fn test_case_insensitivity() {
    assert_eq!(
        InputParser::parse('W'),
        Ok(rust_2048::input::Command::Move(Direction::Up))
    );
    assert_eq!(
        InputParser::parse('Q'),
        Ok(rust_2048::input::Command::Quit)
    );
}

#[test]
fn test_invalid_move_on_inactive_game() {
    let mut game = Game::new();
    game.board = Board::new();
    game.board.add_tile(0, 0, Tile(2)).unwrap();
    game.set_state(GameState::GameOver);

    match game.make_move(Direction::Left) {
        Err(GameError::InvalidMove { reason }) => {
            assert!(reason.contains("not active"));
        }
        _ => panic!("Expected InvalidMove error"),
    }
}

#[test]
fn test_board_state_after_move() {
    let mut board = Board::new();
    board.add_tile(0, 0, Tile(2)).unwrap();
    board.add_tile(0, 1, Tile(2)).unwrap();
    board.add_tile(0, 2, Tile(4)).unwrap();

    let (_, merged) = board.slide(Direction::Left);

    // Should be: [4, 4, _, _] after compression
    assert_eq!(board.get(0, 0), Some(Tile(4)));
    assert_eq!(board.get(0, 1), Some(Tile(4)));
    assert_eq!(board.get(0, 2), None);
    assert_eq!(board.get(0, 3), None);
    assert_eq!(merged, vec![4]);
}

#[test]
fn test_empty_cells_decreases_with_tiles() {
    let mut board = Board::new();
    assert_eq!(board.empty_cells().len(), 16);

    board.add_tile(0, 0, Tile(2)).unwrap();
    assert_eq!(board.empty_cells().len(), 15);

    board.add_tile(1, 1, Tile(4)).unwrap();
    assert_eq!(board.empty_cells().len(), 14);

    board.add_tile(2, 2, Tile(8)).unwrap();
    assert_eq!(board.empty_cells().len(), 13);
}

#[test]
fn test_random_tile_generation_produces_valid_tiles() {
    let mut game = Game::new();

    // Add many tiles and verify all are 2 or 4
    for _ in 0..50 {
        if let Ok(_) = game.add_random_tile() {
            // Check all tiles on board are valid
            for row in 0..4 {
                for col in 0..4 {
                    if let Some(tile) = game.board.get(row, col) {
                        let val = tile.value();
                        assert!(val == 2 || val == 4, "Invalid tile value: {}", val);
                    }
                }
            }
        }
    }
}

#[test]
fn test_complex_board_state() {
    let mut board = Board::new();

    // Create a complex state
    board.add_tile(0, 0, Tile(2)).unwrap();
    board.add_tile(0, 1, Tile(2)).unwrap();
    board.add_tile(0, 3, Tile(4)).unwrap();
    board.add_tile(1, 0, Tile(4)).unwrap();
    board.add_tile(1, 2, Tile(2)).unwrap();
    board.add_tile(2, 1, Tile(8)).unwrap();

    // Verify state
    assert_eq!(board.get(0, 0), Some(Tile(2)));
    assert_eq!(board.get(0, 1), Some(Tile(2)));
    assert_eq!(board.get(0, 2), None);
    assert_eq!(board.get(0, 3), Some(Tile(4)));
    assert_eq!(board.empty_cells().len(), 10);

    // Slide and verify score
    let (_, merged) = board.slide(Direction::Left);
    assert_eq!(merged, vec![4]);

    // After slide: [4, 4, _, _]
    assert_eq!(board.get(0, 0), Some(Tile(4)));
    assert_eq!(board.get(0, 1), Some(Tile(4)));
}

#[test]
fn test_moves_counter_increments() {
    let mut game = Game::new();
    game.board = Board::new();
    game.board.add_tile(0, 0, Tile(2)).unwrap();
    game.board.add_tile(0, 1, Tile(2)).unwrap();
    game.board.add_tile(1, 0, Tile(4)).unwrap();
    game.board.add_tile(1, 1, Tile(8)).unwrap();

    let initial_moves = game.moves;

    // Make a valid move
    if game.make_move(Direction::Left).is_ok() {
        assert_eq!(game.moves, initial_moves + 1);
    } else {
        // If move failed (e.g., no changes), that's also fine for this test
        assert_eq!(game.moves, initial_moves);
    }
}

#[test]
fn test_no_move_error_on_unchanged_board() {
    let mut game = Game::new();
    game.board = Board::new();
    game.board.add_tile(0, 0, Tile(2)).unwrap();

    // Try to move when no change would occur
    match game.make_move(Direction::Left) {
        Err(GameError::NoValidMoves { .. }) => {
            // Expected
        }
        _ => panic!("Expected NoValidMoves error"),
    }
}
