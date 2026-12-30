//! Explore terrain blending across the sixteen chunks of an island map.

use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings},
    prelude::*,
    sprite_render::{TileData, TilemapChunkTileData},
};
use bevy_blended_tilemap::{BlendedTilemapChunk, BlendedTilemapPlugin};

mod shared;
use shared::{ControlPlugin, spawn_camera};

const TILE_SIZE: UVec2 = UVec2::splat(32);
const TILES_PER_MAP_AXIS: u32 = 16;
const TILES_PER_CHUNK_AXIS: u32 = 4;
const CHUNKS_PER_AXIS: u32 = {
    assert!(TILES_PER_CHUNK_AXIS > 0 && TILES_PER_MAP_AXIS.is_multiple_of(TILES_PER_CHUNK_AXIS));
    TILES_PER_MAP_AXIS / TILES_PER_CHUNK_AXIS
};

// Atlas layers: 0 water, 1 sand, 2 soil, 3 grass, 4 rock, 5 snow.
// Rows run south to north.
// Columns run west to east.
#[rustfmt::skip]
const MAP: [u16; TILES_PER_MAP_AXIS.pow(2) as usize] = [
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
        .add_plugins((
            DefaultPlugins,
            BlendedTilemapPlugin,
            ControlPlugin {
                tile_size: TILE_SIZE,
                map_size: TILES_PER_MAP_AXIS,
            },
        ))
        .add_systems(Startup, (spawn_camera, spawn_tilemap))
        .add_systems(PostUpdate, draw_chunk_gizmo)
        .run();
}

#[allow(clippy::needless_pass_by_value)]
fn spawn_tilemap(mut commands: Commands, assets: Res<AssetServer>) {
    let tileset = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.array_layout = Some(ImageArrayLayout::GridCount { columns: 1, rows: 6 });
        })
        .load("atlas.png");

    let chunk_size = chunk_display_size();
    let half_map = (TILE_SIZE * TILES_PER_MAP_AXIS).as_vec2() * 0.5;

    for cy in 0..CHUNKS_PER_AXIS {
        for cx in 0..CHUNKS_PER_AXIS {
            let centre = (UVec2::new(cx, cy).as_vec2() + 0.5) * chunk_size - half_map;

            let x0 = cx * TILES_PER_CHUNK_AXIS;
            let y0 = cy * TILES_PER_CHUNK_AXIS;

            let mut tiles = Vec::with_capacity(TILES_PER_CHUNK_AXIS.pow(2) as usize);
            for y in y0..y0 + TILES_PER_CHUNK_AXIS {
                for x in x0..x0 + TILES_PER_CHUNK_AXIS {
                    let index = MAP[(y * TILES_PER_MAP_AXIS + x) as usize];
                    tiles.push(Some(TileData::from_tileset_index(index)));
                }
            }

            commands.spawn((
                BlendedTilemapChunk {
                    chunk_size: UVec2::splat(TILES_PER_CHUNK_AXIS),
                    tile_display_size: TILE_SIZE,
                    tileset: tileset.clone(),
                    ..default()
                },
                TilemapChunkTileData(tiles),
                Transform::from_translation(centre.extend(0.0)),
            ));
        }
    }
}

fn draw_chunk_gizmo(mut gizmos: Gizmos) {
    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::splat(CHUNKS_PER_AXIS),
        chunk_display_size(),
        LinearRgba::gray(0.05),
    );
}

fn chunk_display_size() -> Vec2 {
    (TILE_SIZE * TILES_PER_CHUNK_AXIS).as_vec2()
}
