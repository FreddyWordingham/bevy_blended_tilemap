//! Adjust blending between four solid colours on a single 2×2 chunk.

use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite_render::{TileData, TilemapChunkTileData},
};
use bevy_blended_tilemap::{BlendedTilemapChunk, BlendedTilemapPlugin};

mod shared;
use shared::{ControlPlugin, spawn_camera};

const TILE_SIZE: UVec2 = UVec2::splat(256);
const TILES_PER_CHUNK_AXIS: u32 = 2;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            BlendedTilemapPlugin,
            ControlPlugin {
                tile_size: TILE_SIZE,
                map_size: TILES_PER_CHUNK_AXIS,
            },
        ))
        .add_systems(Startup, (spawn_camera, spawn_tilemap))
        .run();
}

fn spawn_tilemap(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let tileset = images.add(Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 4,
        },
        TextureDimension::D2,
        vec![
            255, 0, 0, 255, // Red
            0, 255, 0, 255, // Green
            0, 0, 255, 255, // Blue
            255, 255, 0, 255, // Yellow
        ],
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ));

    let tile_data = (0..4)
        .cycle()
        .take(TILES_PER_CHUNK_AXIS.pow(2) as usize)
        .map(|index| Some(TileData::from_tileset_index(index)))
        .collect();

    commands.spawn((
        BlendedTilemapChunk {
            chunk_size: UVec2::splat(TILES_PER_CHUNK_AXIS),
            tile_display_size: TILE_SIZE,
            tileset,
            ..default()
        },
        TilemapChunkTileData(tile_data),
    ));
}
