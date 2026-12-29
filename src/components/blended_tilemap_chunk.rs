use bevy::{prelude::*, sprite_render::AlphaMode2d};

#[derive(Component, Clone, Debug, Default, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default)]
#[component(immutable)]
#[require(Transform, Visibility)]
pub struct BlendedTilemapChunk {
    pub chunk_size: UVec2,
    pub tile_display_size: UVec2,
    pub tileset: Handle<Image>,
    pub alpha_mode: AlphaMode2d,
}
