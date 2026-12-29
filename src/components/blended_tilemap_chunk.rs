use bevy::{
    prelude::*,
    sprite_render::{AlphaMode2d, TilemapChunkTileData},
};

use crate::types::BlendedTilemapLayer;

#[derive(Component, Clone, Debug, Default, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default)]
#[component(immutable)]
#[require(Transform, Visibility)]
pub struct BlendedTilemapChunk {
    pub chunk_size: UVec2,
    pub tile_display_size: UVec2,
    pub tileset: Handle<Image>,
    pub alpha_mode: AlphaMode2d,
    pub layer: BlendedTilemapLayer,
}

impl BlendedTilemapChunk {
    #[must_use]
    pub fn calculate_tile_transform(&self, position: UVec2) -> Transform {
        let size = self.tile_display_size.as_vec2();
        let center = self.chunk_size.as_vec2() * 0.5;
        let offset = (position.as_vec2() + 0.5 - center) * size;
        Transform::from_translation(offset.extend(0.0))
    }

    pub(crate) fn is_valid(&self, data: &TilemapChunkTileData) -> bool {
        self.chunk_size.min_element() > 0
            && self.tile_display_size.min_element() > 0
            && u64::from(self.chunk_size.x) * u64::from(self.chunk_size.y) == data.len() as u64
            && self.chunk_size.checked_mul(self.tile_display_size).is_some()
            && self
                .chunk_size
                .checked_add(UVec2::splat(2))
                .and_then(|p| p.x.checked_mul(p.y))
                .is_some_and(|pixels| i32::try_from(pixels).is_ok())
    }
}
