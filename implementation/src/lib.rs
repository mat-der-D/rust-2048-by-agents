// Library root - re-exports public APIs

pub mod board;
pub mod display;
pub mod error;
pub mod game;
pub mod input;
pub mod rng;
pub mod tile;

// Re-export commonly used types
pub use board::Board;
pub use error::{GameError, GameResult};
pub use game::{Direction, Game, GameState};
pub use input::Command;
pub use rng::{DeterministicSpawner, RandomSpawner, TileSpawner};
pub use tile::Tile;
