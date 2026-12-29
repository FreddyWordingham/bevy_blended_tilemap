use bevy::sprite_render::PackedTileData;

pub(crate) type PackedTileBytes = [u8; size_of::<PackedTileData>()];
