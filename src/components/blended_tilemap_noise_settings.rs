use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default, PartialEq)]
pub struct BlendedTilemapNoiseSettings {
    pub seed: u32,
    pub amplitude: f32,
    pub frequency: f32,
    pub octaves: u32,
}

impl Default for BlendedTilemapNoiseSettings {
    fn default() -> Self {
        Self {
            seed: 0,
            amplitude: 0.20,
            frequency: 1.6,
            octaves: 3,
        }
    }
}
