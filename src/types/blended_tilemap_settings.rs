use bevy::prelude::*;

use crate::types::NoiseSettings;

/// Controls the appearance of terrain boundaries on a tilemap layer.
#[derive(Clone, Copy, Debug, PartialEq, Reflect, FromTemplate)]
#[reflect(Clone, Debug, Default)]
pub struct BlendedTilemapSettings {
    /// Set to `false` to draw the original tiles without blending or displacement.
    pub enabled: bool,
    /// Transition width from `0.0` (sharp) to `1.0` (widest). Defaults to `0.3`.
    pub blend_width: f32,
    /// Displaces terrain boundaries while keeping the tile textures in place.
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
