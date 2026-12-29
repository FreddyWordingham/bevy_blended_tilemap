use bevy::prelude::*;

use crate::components::BlendedTilemapNoiseSettings;

#[derive(Component, Clone, Copy, Debug, PartialEq, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default, PartialEq)]
pub struct BlendedTilemapSettings {
    pub enabled: bool,
    pub blend_width: f32,
    pub noise: BlendedTilemapNoiseSettings,
}

impl Default for BlendedTilemapSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            blend_width: 0.30,
            noise: BlendedTilemapNoiseSettings::default(),
        }
    }
}
