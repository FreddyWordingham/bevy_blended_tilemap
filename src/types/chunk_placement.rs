use bevy::prelude::*;

use crate::{
    components::{BlendedTilemapChunk, BlendedTilemapLayer},
    types::GridKey,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChunkPlacement {
    pub(crate) grid_key: GridKey,
    pub chunk_origin: Vec2,
    pub chunk_size: UVec2,
}

impl ChunkPlacement {
    pub fn new(chunk: &BlendedTilemapChunk, transform: &GlobalTransform, layer: BlendedTilemapLayer) -> Self {
        let world = transform.to_matrix();
        let tile = chunk.tile_display_size.as_vec2();
        let basis = Mat2::from_cols(world.x_axis.xy() * tile.x, world.y_axis.xy() * tile.y);
        let centre = transform.translation();

        let position = if basis.determinant() != 0.0 {
            (basis.as_dmat2().inverse() * centre.xy().as_dvec2()).as_vec2()
        } else {
            Vec2::ZERO
        };

        let bits = |value: f32| {
            if value == 0.0 { 0 } else { value.to_bits() }
        };

        Self {
            grid_key: GridKey {
                layer,
                tileset: chunk.tileset.id(),
                depth: bits(centre.z),
                basis: basis.to_cols_array().map(bits),
            },
            chunk_origin: position - chunk.chunk_size.as_vec2() * 0.5,
            chunk_size: chunk.chunk_size,
        }
    }

    pub(crate) fn source_offset(self, other: Self) -> Option<IVec2> {
        let delta = other.chunk_origin - self.chunk_origin;
        let offset = delta.round();
        let separation = (offset - self.chunk_size.as_vec2()).max(-offset - other.chunk_size.as_vec2());
        ((delta - offset).abs().max_element() <= 0.001 && (0.0..=1.0).contains(&separation.max_element()))
            .then(|| offset.as_ivec2())
    }

    pub(crate) fn buckets(self, margin: f32) -> (IVec2, IVec2) {
        const SIDE: f32 = 32.0;
        let min = (self.chunk_origin - margin) / SIDE;
        let max = (self.chunk_origin + self.chunk_size.as_vec2() - 1.0 + margin) / SIDE;
        (min.floor().as_ivec2(), max.floor().as_ivec2())
    }
}
