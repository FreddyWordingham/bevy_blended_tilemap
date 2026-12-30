//! The README quick start, with water and sand textures generated in memory.

use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite_render::{TileData, TilemapChunkTileData},
};
use bevy_blended_tilemap::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, BlendedTilemapPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn(Camera2d);

    // One pixel per layer, with a different colour for each terrain.
    let tileset = images.add(Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 2,
        },
        TextureDimension::D2,
        vec![
            32, 126, 193, 255, // Water
            241, 210, 140, 255, // Sand
        ],
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ));

    // Rows run left to right, starting at the bottom.
    let tiles = [1, 0, 0, 1].map(|index| Some(TileData::from_tileset_index(index)));

    commands.spawn((
        BlendedTilemapChunk {
            chunk_size: UVec2::splat(2),
            tile_display_size: UVec2::splat(192),
            tileset,
            ..default()
        },
        TilemapChunkTileData(tiles.to_vec()),
    ));
}
