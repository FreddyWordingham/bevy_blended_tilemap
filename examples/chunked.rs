use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings},
    prelude::*,
    sprite_render::{TileData, TilemapChunkTileData},
};
use bevy_blended_tilemap::{BlendedTilemapChunk, BlendedTilemapPlugin, BlendedTilemapSettings};

mod shared;
use shared::{ControlPlugin, spawn_camera};

const TILE_SIZE: u32 = 32;
const TILES_PER_CHUNK_AXIS: u32 = 4;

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
        .add_plugins((
            DefaultPlugins,
            BlendedTilemapPlugin,
            ControlPlugin {
                tile_size: TILE_SIZE,
                map_size: 16,
            },
        ))
        .add_systems(Startup, (spawn_camera, spawn_tilemap))
        .add_systems(PostUpdate, draw_chunk_gizmo)
        .run();
}

fn spawn_tilemap(mut commands: Commands, assets: Res<AssetServer>) {
    let tiles_per_map_axis = MAP.len().isqrt();
    let tiles_per_chunk_axis = TILES_PER_CHUNK_AXIS as usize;
    let chunks_per_axis = tiles_per_map_axis / tiles_per_chunk_axis;

    assert_eq!(tiles_per_map_axis * tiles_per_map_axis, MAP.len());
    assert!(tiles_per_chunk_axis > 0 && tiles_per_map_axis.is_multiple_of(tiles_per_chunk_axis));

    let tileset = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.array_layout = Some(ImageArrayLayout::GridCount { columns: 1, rows: 6 });
        })
        .load("atlas.png");

    let chunk = BlendedTilemapChunk {
        chunk_size: UVec2::splat(TILES_PER_CHUNK_AXIS),
        tile_display_size: UVec2::splat(TILE_SIZE),
        tileset,
        ..default()
    };

    let chunk_width = (TILES_PER_CHUNK_AXIS * TILE_SIZE) as f32;
    let chunk_centre = |c: usize| (c as f32 + 0.5 - chunks_per_axis as f32 / 2.0) * chunk_width;
    for cy in 0..chunks_per_axis {
        for cx in 0..chunks_per_axis {
            let x0 = cx * tiles_per_chunk_axis;
            let y0 = cy * tiles_per_chunk_axis;

            let mut tiles = Vec::with_capacity(tiles_per_chunk_axis * tiles_per_chunk_axis);

            for y in y0..y0 + tiles_per_chunk_axis {
                for x in x0..x0 + tiles_per_chunk_axis {
                    let index = MAP[y * tiles_per_map_axis + x];
                    tiles.push(Some(TileData::from_tileset_index(index)));
                }
            }

            commands.spawn((
                chunk.clone(),
                TilemapChunkTileData(tiles),
                BlendedTilemapSettings::default(),
                Transform::from_xyz(chunk_centre(cx), chunk_centre(cy), 0.0),
            ));
        }
    }
}

fn draw_chunk_gizmo(mut gizmos: Gizmos) {
    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::splat(16 / TILES_PER_CHUNK_AXIS),
        Vec2::splat((TILES_PER_CHUNK_AXIS * TILE_SIZE) as f32),
        LinearRgba::gray(0.05),
    );
}
