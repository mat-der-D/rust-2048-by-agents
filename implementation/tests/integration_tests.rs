use rust_2048::{
    Board, DeterministicSpawner, Direction, Game, GameError, GameState, Tile, TileSpawner,
};

#[test]
fn test_complete_game_scenario() {
    // Create game with deterministic spawner
    let spawner = Box::new(DeterministicSpawner::new(
        vec![2, 2, 4, 2],
        vec![0, 1, 2, 3],
    ));
    let game = Game::with_spawner(spawner).unwrap();

    // Initial state
    assert_eq!(game.state(), GameState::Playing);
    assert_eq!(game.score(), 0);

    // Game should have 2 initial tiles
    assert_eq!(game.board().empty_cells().len(), 14);
}

#[test]
fn test_full_game_with_moves() {
    // Create a controlled game scenario
    let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
    let board = Board::from_values([[2, 2, 4, 4], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

    // Make a move that should merge tiles
    game.make_move(Direction::Left).unwrap();

    // Check that tiles merged correctly
    assert_eq!(game.board().get(0, 0).unwrap().value(), 4);
    assert_eq!(game.board().get(0, 1).unwrap().value(), 8);

    // Check score increased
    assert_eq!(game.score(), 12); // 4 + 8
}

#[test]
fn test_victory_condition() {
    // Create a board close to victory
    let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
    let board = Board::from_values([[1024, 1024, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

    // Merge to create 2048
    game.make_move(Direction::Left).unwrap();

    // Should be in Won state
    assert_eq!(game.state(), GameState::Won);
    assert_eq!(game.board().max_tile(), 2048);
}

#[test]
fn test_game_over_detection() {
    // Create a full board with no valid moves
    let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
    let board = Board::from_values([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]])
        .unwrap();
    let game = Game::with_board(board, 0, GameState::GameOver, spawner);

    assert_eq!(game.state(), GameState::GameOver);
    assert!(!game.board().has_valid_moves());
}

#[test]
fn test_invalid_move_handling() {
    // Create a board where left move is invalid
    let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
    let board = Board::from_values([[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let mut game = Game::with_board(board, 0, GameState::Playing, spawner);

    // Try to move left (should fail - tile already at left)
    let result = game.make_move(Direction::Left);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), GameError::InvalidMove(_)));
}

#[test]
fn test_sliding_all_directions() {
    // Test Up
    let mut board = Board::from_values([[0, 0, 0, 0], [2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, _) = board.slide_up().unwrap();
    assert!(changed);
    assert_eq!(board.get(0, 0).unwrap().value(), 2);

    // Test Down
    let mut board = Board::from_values([[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, _) = board.slide_down().unwrap();
    assert!(changed);
    assert_eq!(board.get(3, 0).unwrap().value(), 2);

    // Test Left
    let mut board = Board::from_values([[0, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, _) = board.slide_left().unwrap();
    assert!(changed);
    assert_eq!(board.get(0, 0).unwrap().value(), 2);

    // Test Right
    let mut board = Board::from_values([[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, _) = board.slide_right().unwrap();
    assert!(changed);
    assert_eq!(board.get(0, 3).unwrap().value(), 2);
}

#[test]
fn test_complex_merge_scenario() {
    // Test multiple merges in one move
    let mut board = Board::from_values([[2, 2, 4, 4], [2, 2, 4, 4], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, score) = board.slide_left().unwrap();

    assert!(changed);
    assert_eq!(score, 24); // Two 4s (8 each) + Two 8s (16 each) = 8+8+8 = 24... wait
                           // Actually: row 1: 2+2=4, 4+4=8, score = 4+8 = 12
                           // row 2: 2+2=4, 4+4=8, score = 4+8 = 12
                           // Total = 24
    assert_eq!(board.get(0, 0).unwrap().value(), 4);
    assert_eq!(board.get(0, 1).unwrap().value(), 8);
    assert_eq!(board.get(1, 0).unwrap().value(), 4);
    assert_eq!(board.get(1, 1).unwrap().value(), 8);
}

#[test]
fn test_score_calculation() {
    let mut board = Board::from_values([[2, 2, 0, 0], [4, 4, 0, 0], [8, 8, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (_, score) = board.slide_left().unwrap();

    // 2+2=4 (score 4), 4+4=8 (score 8), 8+8=16 (score 16)
    assert_eq!(score, 28);
}

#[test]
fn test_no_merge_different_values() {
    let mut board = Board::from_values([[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, score) = board.slide_left().unwrap();

    // No change because tiles are already at left and all different
    assert!(!changed);
    assert_eq!(score, 0);
}

#[test]
fn test_spawn_fills_random_cell() {
    let mut board = Board::from_values([[2, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let mut spawner = DeterministicSpawner::new(vec![4], vec![5]);

    let initial_empty = board.empty_cells().len();
    board.spawn_random_tile(&mut spawner).unwrap();
    assert_eq!(board.empty_cells().len(), initial_empty - 1);
}

#[test]
fn test_tile_validation() {
    // Valid tiles
    assert!(Tile::new(0).is_ok());
    assert!(Tile::new(2).is_ok());
    assert!(Tile::new(4).is_ok());
    assert!(Tile::new(2048).is_ok());

    // Invalid tiles
    assert!(Tile::new(3).is_err());
    assert!(Tile::new(5).is_err());
    assert!(Tile::new(100).is_err());
}

#[test]
fn test_board_boundaries() {
    let board = Board::new();

    // Valid access
    assert!(board.get(0, 0).is_some());
    assert!(board.get(3, 3).is_some());

    // Invalid access
    assert!(board.get(4, 0).is_none());
    assert!(board.get(0, 4).is_none());
    assert!(board.get(5, 5).is_none());
}

#[test]
fn test_continue_after_victory() {
    let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0]));
    let board = Board::from_values([[2048, 2, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let mut game = Game::with_board(board, 2048, GameState::Won, spawner);

    // Should still be able to make moves after winning
    let result = game.make_move(Direction::Right);
    assert!(result.is_ok());
}

#[test]
fn test_empty_cells_tracking() {
    let mut board = Board::new();
    assert_eq!(board.empty_cells().len(), 16);

    board.set(0, 0, Tile::new(2).unwrap()).unwrap();
    assert_eq!(board.empty_cells().len(), 15);

    board.set(1, 1, Tile::new(4).unwrap()).unwrap();
    assert_eq!(board.empty_cells().len(), 14);
}

#[test]
fn test_max_tile_tracking() {
    let board = Board::from_values([[2, 4, 8, 16], [32, 64, 128, 256], [512, 1024, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    assert_eq!(board.max_tile(), 1024);
}

#[test]
fn test_deterministic_spawner() {
    let mut spawner = DeterministicSpawner::new(vec![2, 4, 2], vec![0, 1, 2]);

    assert_eq!(spawner.random_tile_value(), 2);
    assert_eq!(spawner.random_tile_value(), 4);
    assert_eq!(spawner.random_tile_value(), 2);
    assert_eq!(spawner.random_tile_value(), 2); // Wraps around

    assert_eq!(spawner.random_index(10), 0);
    assert_eq!(spawner.random_index(10), 1);
    assert_eq!(spawner.random_index(10), 2);
    assert_eq!(spawner.random_index(10), 0); // Wraps around
}

#[test]
fn test_game_reset() {
    let spawner = Box::new(DeterministicSpawner::new(vec![2], vec![0, 1]));
    let board = Board::from_values([[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let mut game = Game::with_board(board, 100, GameState::Playing, spawner);

    // Reset
    game.reset().unwrap();

    assert_eq!(game.score(), 0);
    assert_eq!(game.state(), GameState::Playing);
    assert_eq!(game.board().empty_cells().len(), 14); // 2 initial tiles
}

#[test]
fn test_slide_with_gaps() {
    // Test that tiles slide over gaps correctly
    let mut board = Board::from_values([[2, 0, 0, 2], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, score) = board.slide_left().unwrap();

    assert!(changed);
    assert_eq!(score, 4); // 2+2=4
    assert_eq!(board.get(0, 0).unwrap().value(), 4);
    assert_eq!(board.get(0, 1).unwrap().value(), 0);
}

#[test]
fn test_no_double_merge() {
    // Test that tiles don't merge twice in one move
    let mut board = Board::from_values([[2, 2, 4, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]])
        .unwrap();
    let (changed, score) = board.slide_left().unwrap();

    assert!(changed);
    assert_eq!(score, 4); // Only 2+2=4, not merging with the 4
    assert_eq!(board.get(0, 0).unwrap().value(), 4);
    assert_eq!(board.get(0, 1).unwrap().value(), 4);
    assert_eq!(board.get(0, 2).unwrap().value(), 0);
}
