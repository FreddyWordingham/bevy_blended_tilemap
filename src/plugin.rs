use bevy::{
    asset::{AssetEventSystems, embedded_asset},
    camera::visibility::VisibilitySystems,
    prelude::*,
    shader::load_shader_library,
    sprite_render::{Material2dPlugin, TilemapChunkMeshCache},
};

use crate::{
    components::BlendedTilemapChunk,
    materials::BlendedTilemapMaterial,
    resources::{BlendedTilemapLayers, ChunkIndex, DirtyChunks},
    systems::{sync_chunks, update_textures},
    types::{BlendedTilemapLayer, BlendedTilemapSettings, NoiseSettings},
};

/// Registers the tilemap renderer and keeps neighbouring chunk borders in sync.
pub struct BlendedTilemapPlugin;

impl Plugin for BlendedTilemapPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/blended_tilemap.wesl");
        load_shader_library!(app, "shaders/blending.wesl");
        load_shader_library!(app, "shaders/noise.wesl");

        app.add_plugins(Material2dPlugin::<BlendedTilemapMaterial>::default())
            .register_type::<BlendedTilemapChunk>()
            .register_type::<BlendedTilemapLayer>()
            .register_type::<BlendedTilemapSettings>()
            .register_type::<NoiseSettings>()
            .init_resource::<BlendedTilemapLayers>()
            .init_resource::<ChunkIndex>()
            .init_resource::<DirtyChunks>()
            .init_resource::<TilemapChunkMeshCache>()
            .add_systems(
                PostUpdate,
                (sync_chunks, update_textures)
                    .chain()
                    .after(TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .before(VisibilitySystems::VisibilityPropagate),
            );
    }
}
