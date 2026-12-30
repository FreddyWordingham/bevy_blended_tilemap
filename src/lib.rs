//! GPU terrain blending for Bevy's 2D tilemaps.
//!
//! Add [`BlendedTilemapPlugin`] after Bevy's default plugins, then spawn a
//! [`BlendedTilemapChunk`] with [`bevy::sprite_render::TilemapChunkTileData`].
//! Adjust blending for all chunks on a layer through [`BlendedTilemapLayers`].

mod components;
mod materials;
mod plugin;
mod resources;
mod systems;
mod types;
mod uniforms;

pub use components::BlendedTilemapChunk;
pub use plugin::BlendedTilemapPlugin;
pub use resources::BlendedTilemapLayers;
pub use types::{BlendedTilemapLayer, BlendedTilemapSettings, NoiseSettings};

/// The plugin, chunk component and layer settings used to build a tilemap.
pub mod prelude {
    pub use crate::{
        BlendedTilemapChunk, BlendedTilemapLayer, BlendedTilemapLayers, BlendedTilemapPlugin, BlendedTilemapSettings,
        NoiseSettings,
    };
}
