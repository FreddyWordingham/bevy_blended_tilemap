use bevy::prelude::*;

/// Procedural noise applied to terrain boundaries across a layer.
#[derive(Clone, Copy, Debug, PartialEq, Reflect, FromTemplate)]
#[reflect(Clone, Debug, Default)]
pub struct NoiseSettings {
    /// Selects a repeatable displacement pattern.
    pub seed: u32,
    /// Maximum displacement per axis in tile units, clamped to `0.0..=0.49` for rendering.
    pub amplitude: f32,
    /// Base noise frequency in lattice cells per tile. Zero disables displacement.
    pub frequency: f32,
    /// Number of noise octaves combined, clamped to `1..=6` for rendering.
    pub octaves: u32,
}

impl Default for NoiseSettings {
    fn default() -> Self {
        Self {
            seed: 0,
            amplitude: 0.20,
            frequency: 1.6,
            octaves: 3,
        }
    }
}
