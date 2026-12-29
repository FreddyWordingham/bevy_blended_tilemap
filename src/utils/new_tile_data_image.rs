use bevy::{prelude::*, sprite_render::make_chunk_tile_data_image};

use crate::types::PackedTileBytes;

pub(crate) fn new_tile_data_image(size: UVec2) -> Image {
    let padded = size + UVec2::splat(2);
    let mut image = make_chunk_tile_data_image(&padded, &[]);
    let pixels = padded.element_product() as usize;
    image.data = Some(vec![0; pixels * size_of::<PackedTileBytes>()]);
    image
}
