use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings},
    prelude::*,
    sprite_render::{TileData, TilemapChunkTileData},
};
use bevy_blended_tilemap::{BlendedTilemapChunk, BlendedTilemapPlugin, BlendedTilemapSettings};

const TILE_SIZE: u32 = 32;

// Atlas layers: 0 water, 1 sand, 2 soil, 3 grass, 4 rock, 5 snow.
// Rows run south to north.
// Columns run west to east.
#[rustfmt::skip]
const MAP: [u16; 16 * 16] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0,
    0, 0, 0, 0, 1, 1, 3, 3, 1, 1, 1, 3, 1, 0, 0, 0,
    0, 0, 0, 1, 4, 2, 3, 3, 3, 3, 3, 3, 4, 1, 0, 0,
    0, 0, 1, 4, 4, 2, 3, 3, 3, 1, 1, 3, 4, 1, 0, 0,
    0, 1, 3, 2, 2, 3, 3, 3, 1, 0, 0, 1, 3, 1, 0, 0,
    0, 1, 3, 3, 3, 3, 3, 1, 0, 0, 0, 0, 1, 3, 1, 0,
    0, 0, 1, 3, 3, 2, 3, 1, 0, 0, 0, 0, 1, 3, 4, 0,
    0, 0, 3, 2, 2, 2, 3, 3, 1, 1, 0, 0, 1, 3, 1, 0,
    0, 1, 3, 4, 4, 2, 2, 3, 3, 3, 1, 0, 0, 1, 1, 0,
    0, 1, 4, 5, 5, 4, 4, 3, 1, 1, 1, 0, 0, 0, 0, 0,
    0, 0, 4, 4, 5, 4, 4, 3, 1, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 1, 3, 4, 4, 3, 1, 0, 0, 0, 1, 1, 0, 0, 0,
    0, 0, 0, 1, 3, 3, 1, 0, 0, 0, 1, 3, 4, 1, 0, 0,
    0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, BlendedTilemapPlugin))
        .add_systems(Startup, (spawn_camera, spawn_tilemap))
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_tilemap(mut commands: Commands, assets: Res<AssetServer>) {
    let tiles_per_chunk_axis = MAP.len().isqrt();
    assert!(tiles_per_chunk_axis.pow(2) == MAP.len(), "MAP must be a square array");

    let tileset = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.array_layout = Some(ImageArrayLayout::GridCount { columns: 1, rows: 6 });
        })
        .load("atlas.png");

    let tile_data = MAP
        .iter()
        .map(|&index| {
            Some(TileData {
                tileset_index: index,
                ..default()
            })
        })
        .collect::<Vec<_>>();

    let chunk = BlendedTilemapChunk {
        chunk_size: UVec2::splat(tiles_per_chunk_axis as u32),
        tile_display_size: UVec2::splat(TILE_SIZE),
        tileset,
        ..default()
    };
    commands.spawn((chunk, TilemapChunkTileData(tile_data), BlendedTilemapSettings::default()));
}
