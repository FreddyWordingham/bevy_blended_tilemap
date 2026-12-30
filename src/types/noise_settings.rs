use bevy::prelude::*;

/// Procedural displacement of terrain boundaries in tile coordinates.
///
/// The shader samples noise on a grid shared by neighbouring chunks.
/// This keeps the pattern continuous across their borders.
/// The displacement changes how the renderer weighs nearby terrain, leaving tile positions and texture coordinates intact.
///
/// Adjust [`amplitude`](Self::amplitude) to change how far an edge moves and [`frequency`](Self::frequency) to change the size of its features.
/// Setting either to zero skips noise sampling while preserving terrain blending.
///
/// The ranges below apply when rendering.
/// Non-finite values become zero in the shader inputs.
/// The values stored in the layer remain unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Reflect, FromTemplate)]
#[reflect(Clone, Debug, Default)]
pub struct NoiseSettings {
    /// Selects the noise pattern.
    /// Defaults to `0`.
    ///
    /// Reuse the same seed, grid coordinates and noise parameters to reproduce a pattern.
    /// Changing the seed affects every chunk on the layer.
    pub seed: u32,
    /// Maximum displacement along each axis in tile units.
    /// Defaults to `0.2`.
    ///
    /// For a 32-unit tile, `0.25` allows up to 8 units of displacement per axis before scaling.
    /// The renderer clamps this value to `0.0..=0.49` so the original tile stays within the four samples considered at each pixel.
    pub amplitude: f32,
    /// Base frequency in noise grid cells per tile.
    /// Defaults to `1.6`.
    ///
    /// At `0.5`, one grid cell spans two tiles.
    /// At `2.0`, it spans half a tile, producing finer variations.
    /// The renderer clamps the frequency to `0.0..=64.0`.
    pub frequency: f32,
    /// Number of noise octaves to combine.
    /// Defaults to `3` and is clamped to `1..=6`.
    ///
    /// Each additional octave doubles the frequency and halves the weight.
    /// The shader normalises the weights to preserve the displacement limit.
    /// More octaves add finer detail and increase work per pixel.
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
