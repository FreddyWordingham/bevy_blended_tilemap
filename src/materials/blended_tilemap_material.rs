use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d},
};

use crate::uniforms::BlendedTilemapUniform;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct BlendedTilemapMaterial {
    pub alpha_mode: AlphaMode2d,

    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    pub tileset: Handle<Image>,

    #[texture(2, sample_type = "u_int")]
    pub tile_data: Handle<Image>,

    #[uniform(3)]
    pub params: BlendedTilemapUniform,
}

impl Material2d for BlendedTilemapMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://bevy_blended_tilemap/shaders/blended_tilemap.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        self.alpha_mode
    }
}
