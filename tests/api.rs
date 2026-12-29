//! Compile and use both renderers in the same application.

use bevy::{
    prelude::*,
    sprite_render::{AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData},
};
use bevy_blended_tilemap::prelude::*;

#[test]
fn tile_centres_match_bevy_for_rectangular_chunks() {
    let blended = BlendedTilemapChunk {
        chunk_size: UVec2::new(5, 4),
        tile_display_size: UVec2::new(7, 16),
        tileset: Handle::default(),
        alpha_mode: AlphaMode2d::Mask(0.5),
        layer: BlendedTilemapLayer(7),
    };
    let standard = TilemapChunk {
        chunk_size: blended.chunk_size,
        tile_display_size: blended.tile_display_size,
        tileset: blended.tileset.clone(),
        alpha_mode: blended.alpha_mode,
    };

    // Bevy also extrapolates positions outside the chunk.
    for position in [UVec2::ZERO, UVec2::new(2, 1), UVec2::new(4, 3), UVec2::new(9, 9)] {
        assert_eq!(
            blended.calculate_tile_transform(position),
            standard.calculate_tile_transform(position),
            "centre of tile {position:?}"
        );
    }
    assert_eq!(
        blended.calculate_tile_transform(UVec2::ZERO).translation,
        Vec3::new(-14., -24., 0.)
    );
}

#[test]
fn native_tile_data_can_be_edited_on_a_blended_chunk() {
    let mut world = World::new();
    let size = UVec2::splat(2);
    let id = world
        .spawn((
            BlendedTilemapChunk {
                chunk_size: size,
                tile_display_size: UVec2::ONE,
                ..default()
            },
            TilemapChunkTileData::from_y_down_tiles(
                size,
                vec![Some(TileData::from_tileset_index(4)), None, Some(TileData::default()), None],
            ),
        ))
        .id();

    let mut data = world.get_mut::<TilemapChunkTileData>(id).unwrap();
    data[2].as_mut().unwrap().orientation = TileOrientation::Rotate90;
    let top_left = data.tile_data_from_tile_pos(size, UVec2::Y).unwrap();
    assert_eq!(top_left.tileset_index, 4);
    assert_eq!(top_left.orientation, TileOrientation::Rotate90);
    assert!(data.tile_data_from_tile_pos(size, UVec2::X).is_none());

    let entity = world.entity(id);
    assert!(entity.contains::<Transform>());
    assert!(entity.contains::<Visibility>());
    assert!(!entity.contains::<TilemapChunk>());
    assert_eq!(entity.get::<BlendedTilemapChunk>().unwrap().layer, BlendedTilemapLayer(0));
}

#[test]
fn unconfigured_layers_use_the_documented_defaults() {
    let layers = BlendedTilemapLayers::default();
    let expected = BlendedTilemapSettings {
        enabled: true,
        blend_width: 0.3,
        noise: NoiseSettings {
            seed: 0,
            amplitude: 0.2,
            frequency: 1.6,
            octaves: 3,
        },
    };
    assert_eq!(layers.get(BlendedTilemapLayer(0)), expected);
    assert_eq!(layers.get(BlendedTilemapLayer(u32::MAX)), expected);
}

#[test]
fn layer_edits_replacements_and_removals_are_independent() {
    let mut layers = BlendedTilemapLayers::default();
    let ground = BlendedTilemapLayer(0);
    let water = BlendedTilemapLayer(17);
    let disabled = BlendedTilemapSettings {
        enabled: false,
        ..default()
    };
    layers.set(ground, disabled);
    layers.get_mut(water).noise.seed = 42;
    assert_eq!(layers.get(ground), disabled);
    assert_eq!(layers.get(water).noise.seed, 42);

    layers.set(water, disabled);
    assert_eq!(layers.get(water), disabled);
    layers.remove(water);
    assert_eq!(layers.get(water), BlendedTilemapSettings::default());
    assert_eq!(layers.get(ground), disabled);
    assert_eq!(*layers.get_mut(water), BlendedTilemapSettings::default());
}
