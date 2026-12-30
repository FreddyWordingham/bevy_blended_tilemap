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

/// Renders [`BlendedTilemapChunk`] entities and keeps neighbouring borders in sync.
///
/// Add this once after `DefaultPlugins`.
/// The plugin embeds its shaders and initialises [`BlendedTilemapLayers`], so a startup system can configure layers before any chunks exist.
///
/// ```no_run
/// use bevy::prelude::*;
/// use bevy_blended_tilemap::prelude::*;
///
/// fn main() {
///     App::new()
///         .add_plugins((DefaultPlugins, BlendedTilemapPlugin))
///         .add_systems(Startup, configure_ground)
///         .run();
/// }
///
/// fn configure_ground(mut layers: ResMut<BlendedTilemapLayers>) {
///     let ground = layers.get_mut(BlendedTilemapLayer(0));
///     ground.blend_width = 0.4;
///     ground.noise.seed = 42;
/// }
/// ```
///
/// The plugin reads changes in `PostUpdate` after transform propagation.
/// Make tile edits, transform changes and layer adjustments in `Update` to have them picked up in the same frame.
///
/// Bevy's built-in `TilemapChunk` and blended chunks can coexist on separate entities.
/// If both components are on the same entity, the built-in renderer takes precedence.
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
