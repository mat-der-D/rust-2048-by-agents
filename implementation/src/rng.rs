use rand::Rng;

/// Trait for random number generation abstraction
/// Allows dependency injection for testing with deterministic RNG
pub trait TileSpawner {
    /// Returns a random tile value (2 or 4)
    /// 90% chance of 2, 10% chance of 4
    fn random_tile_value(&mut self) -> u32;

    /// Returns a random index from 0 to max (exclusive)
    fn random_index(&mut self, max: usize) -> usize;
}

/// Production RNG using the rand crate
pub struct RandomSpawner {
    rng: rand::rngs::ThreadRng,
}

impl RandomSpawner {
    pub fn new() -> Self {
        Self {
            rng: rand::thread_rng(),
        }
    }
}

impl Default for RandomSpawner {
    fn default() -> Self {
        Self::new()
    }
}

impl TileSpawner for RandomSpawner {
    fn random_tile_value(&mut self) -> u32 {
        // 90% chance of 2, 10% chance of 4
        if self.rng.gen_bool(0.9) {
            2
        } else {
            4
        }
    }

    fn random_index(&mut self, max: usize) -> usize {
        self.rng.gen_range(0..max)
    }
}

/// Deterministic RNG for testing
pub struct DeterministicSpawner {
    values: Vec<u32>,
    indices: Vec<usize>,
    value_index: usize,
    index_index: usize,
}

impl DeterministicSpawner {
    /// Creates a new deterministic spawner with predefined sequences
    pub fn new(values: Vec<u32>, indices: Vec<usize>) -> Self {
        Self {
            values,
            indices,
            value_index: 0,
            index_index: 0,
        }
    }

    /// Creates a spawner that always returns 2 and index 0
    pub fn always_two_at_zero() -> Self {
        Self::new(vec![2], vec![0])
    }
}

impl TileSpawner for DeterministicSpawner {
    fn random_tile_value(&mut self) -> u32 {
        let value = self.values[self.value_index % self.values.len()];
        self.value_index += 1;
        value
    }

    fn random_index(&mut self, _max: usize) -> usize {
        let index = self.indices[self.index_index % self.indices.len()];
        self.index_index += 1;
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_random_spawner_tile_values() {
        let mut spawner = RandomSpawner::new();
        // Test that we only get 2 or 4
        for _ in 0..100 {
            let value = spawner.random_tile_value();
            assert!(value == 2 || value == 4);
        }
    }

    #[test]
    fn test_random_spawner_index() {
        let mut spawner = RandomSpawner::new();
        for _ in 0..100 {
            let index = spawner.random_index(16);
            assert!(index < 16);
        }
    }

    #[test]
    fn test_deterministic_spawner() {
        let mut spawner = DeterministicSpawner::new(vec![2, 4], vec![0, 1, 2]);

        assert_eq!(spawner.random_tile_value(), 2);
        assert_eq!(spawner.random_tile_value(), 4);
        assert_eq!(spawner.random_tile_value(), 2); // Wraps around

        assert_eq!(spawner.random_index(10), 0);
        assert_eq!(spawner.random_index(10), 1);
        assert_eq!(spawner.random_index(10), 2);
        assert_eq!(spawner.random_index(10), 0); // Wraps around
    }

    #[test]
    fn test_always_two_at_zero() {
        let mut spawner = DeterministicSpawner::always_two_at_zero();
        assert_eq!(spawner.random_tile_value(), 2);
        assert_eq!(spawner.random_tile_value(), 2);
        assert_eq!(spawner.random_index(10), 0);
        assert_eq!(spawner.random_index(10), 0);
    }

    #[test]
    fn test_random_spawner_default() {
        let spawner = RandomSpawner::default();
        // Just ensure it was created
        assert!(std::mem::size_of_val(&spawner) > 0);
    }
}
