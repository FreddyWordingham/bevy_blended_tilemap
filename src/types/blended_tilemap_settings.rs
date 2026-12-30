use bevy::prelude::*;

use crate::types::NoiseSettings;

/// Controls how terrain textures meet on one [tilemap layer](crate::BlendedTilemapLayer).
///
/// Edit these values through [`BlendedTilemapLayers`](crate::BlendedTilemapLayers).
/// The renderer groups nearby samples by tileset index before blending, so several tiles of the same terrain contribute to a single boundary.
///
/// | Desired appearance | Settings to change |
/// | --- | --- |
/// | Original tile grid | `enabled = false` |
/// | Sharp, irregular boundaries | `blend_width = 0.0` with noise active |
/// | Soft boundaries without displacement | `noise.amplitude = 0.0` with positive `blend_width` |
/// | Soft, irregular boundaries | Use the defaults |
///
/// The renderer clamps values when preparing shader inputs.
/// It treats non-finite floating-point settings as zero and leaves the stored values unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Reflect, FromTemplate)]
#[reflect(Clone, Debug, Default)]
pub struct BlendedTilemapSettings {
    /// Enables terrain blending and boundary displacement.
    /// Defaults to `true`.
    ///
    /// When disabled, each pixel samples only its own tile.
    /// Tint, orientation, visibility and the chunk's alpha mode still apply.
    pub enabled: bool,
    /// Relative width of transitions between terrains.
    /// Defaults to `0.3`.
    ///
    /// Values are clamped to `0.0..=1.0` for rendering.
    /// Higher values let neighbouring terrains mix over a wider area.
    /// At zero, the terrain with the greatest combined coverage wins.
    /// Noise can still move the boundary, and tiles with the winning index can still mix their tints.
    pub blend_width: f32,
    /// Shapes the boundary without moving the underlying texture coordinates.
    ///
    /// Set [`NoiseSettings::amplitude`] to zero to keep the current blend width while removing displacement.
    pub noise: NoiseSettings,
}

impl Default for BlendedTilemapSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            blend_width: 0.30,
            noise: NoiseSettings::default(),
        }
    }
}
