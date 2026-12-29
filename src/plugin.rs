use bevy::{asset::embedded_asset, prelude::*, shader::load_shader_library};

pub struct BlendedTilemapPlugin;

impl Plugin for BlendedTilemapPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/blended_tilemap.wesl");
        load_shader_library!(app, "shaders/blending.wesl");
        load_shader_library!(app, "shaders/noise.wesl");
    }
}
