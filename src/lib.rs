//! Blend terrain textures across the edges and corners of Bevy tilemap chunks.
//!
//! Give each terrain a texture and paint the map with ordinary Bevy [`TileData`][tile].
//! The GPU blends nearby terrain samples, so a shoreline can curve through a grid of water and sand tiles without requiring separate textures for each possible transition.
//!
//! # Quick start
//!
//! In a Bevy 0.20 app, register [`BlendedTilemapPlugin`] after `DefaultPlugins`.
//! Spawn a [`BlendedTilemapChunk`] and [`TilemapChunkTileData`][data] on the same entity.
//!
//! This 2×2 map uses two one-pixel textures, so it runs without external assets.
//!
//! ```no_run
#![doc = include_str!("../examples/quickstart.rs")]
//! ```
//!
//! # Working with a map
//!
//! - **Change a tile** by editing its entry in `TilemapChunkTileData`.
//!   Use `None` to leave a hole.
//!   See [tile order and editing](BlendedTilemapChunk#tile-order-and-editing).
//! - **Join chunks** by placing them on the same grid and sharing a tileset handle and [`BlendedTilemapLayer`].
//!   See [joining chunks](BlendedTilemapChunk#joining-chunks).
//! - **Tune the transitions** through [`BlendedTilemapLayers`].
//!   [`BlendedTilemapSettings`] controls how softly terrains mix and [`NoiseSettings`] controls the shape of the boundary.
//!
//! # Migrating from Bevy's renderer
//!
//! Replace [`TilemapChunk`][stock] with [`BlendedTilemapChunk`] and keep the existing tile data, tileset and transform.
//! If you specify every field in the chunk literal, add `layer: BlendedTilemapLayer(0)`.
//! Using `..default()` already selects layer zero.
//!
//! [tile]: https://docs.rs/bevy/0.20/bevy/sprite_render/struct.TileData.html
//! [data]: https://docs.rs/bevy/0.20/bevy/sprite_render/struct.TilemapChunkTileData.html
//! [stock]: https://docs.rs/bevy/0.20/bevy/sprite_render/struct.TilemapChunk.html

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

/// Imports the plugin, chunk component, layer ID, resource and settings types.
///
/// Use this alongside Bevy's prelude.
/// The tile data types come directly from [`bevy::sprite_render`](https://docs.rs/bevy/0.20/bevy/sprite_render/index.html).
///
/// ```
/// use bevy::prelude::*;
/// use bevy::sprite_render::{TileData, TilemapChunkTileData};
/// use bevy_blended_tilemap::prelude::*;
/// ```
pub mod prelude {
    pub use crate::{
        BlendedTilemapChunk, BlendedTilemapLayer, BlendedTilemapLayers, BlendedTilemapPlugin, BlendedTilemapSettings,
        NoiseSettings,
    };
}
