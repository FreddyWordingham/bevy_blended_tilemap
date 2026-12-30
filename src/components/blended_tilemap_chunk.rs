use bevy::{
    prelude::*,
    sprite_render::{AlphaMode2d, TilemapChunkTileData},
};

use crate::types::BlendedTilemapLayer;

/// A rectangular group of tiles centred on the entity's transform.
///
/// Supply one [`TilemapChunkTileData`] entry per tile, starting at the bottom
/// left and proceeding row by row. The plugin fills the border from neighbours.
#[derive(Component, Clone, Debug, Default, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default)]
#[component(immutable)]
#[require(Transform, Visibility)]
pub struct BlendedTilemapChunk {
    /// Number of columns and rows in this chunk.
    pub chunk_size: UVec2,
    /// Width and height of each tile in local units before scaling.
    pub tile_display_size: UVec2,
    /// Texture array indexed by each tile's `tileset_index`.
    pub tileset: Handle<Image>,
    /// How the renderer handles transparency in the blended colour.
    pub alpha_mode: AlphaMode2d,
    /// Layer whose settings and neighbouring tiles this chunk uses.
    pub layer: BlendedTilemapLayer,
}

impl BlendedTilemapChunk {
    /// Returns the tile centre in chunk-local space, counting from the bottom left.
    /// Positions outside the chunk are extrapolated.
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
