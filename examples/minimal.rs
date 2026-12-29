use bevy::{
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite_render::{TileData, TilemapChunkTileData},
};
use bevy_blended_tilemap::{BlendedTilemapChunk, BlendedTilemapPlugin, BlendedTilemapSettings};

mod shared;
use shared::{ControlPlugin, spawn_camera};

const TILE_SIZE: u32 = 256;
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

    let mut tile_data = Vec::with_capacity(TILES_PER_CHUNK_AXIS.pow(2) as usize);
    for y in 0..TILES_PER_CHUNK_AXIS as u16 {
        for x in 0..TILES_PER_CHUNK_AXIS as u16 {
            tile_data.push(Some(TileData {
                tileset_index: (x + (y * TILES_PER_CHUNK_AXIS as u16)) % 4,
                ..default()
            }));
        }
    }

    let chunk = BlendedTilemapChunk {
        chunk_size: UVec2::splat(TILES_PER_CHUNK_AXIS),
        tile_display_size: UVec2::splat(TILE_SIZE),
        tileset,
        ..default()
    };
    commands.spawn((chunk, TilemapChunkTileData(tile_data), BlendedTilemapSettings::default()));
}
