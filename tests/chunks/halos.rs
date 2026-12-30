//! Inspect the one-tile border (halo) of the images prepared for rendering.

use std::f32::consts::FRAC_PI_2;

use bevy::{
    prelude::*,
    sprite_render::{PackedTileData, TileData, TileOrientation, TilemapChunkTileData},
};
use bevy_blended_tilemap::prelude::*;

use super::harness::{app, change_layer, spawn, update_and_capture};

#[test]
fn same_size_chunks_share_a_mesh_but_have_independent_padded_images() {
    let mut app = app();
    let size = UVec2::splat(64);
    let a = spawn(&mut app, size, IVec2::splat(-64), 5);
    let b = spawn(&mut app, size, IVec2::ZERO, 6);
    let world = app.world();
    assert_eq!(world.get::<Mesh2d>(a.entity), world.get::<Mesh2d>(b.entity));
    assert_ne!(a.image, b.image);
    assert_eq!(world.get::<TilemapChunkTileData>(a.entity).unwrap().len(), 4096);
    assert_eq!(a.texel(&app, -1, 0), [5, u16::MAX, u16::MAX, 1]);
    assert_eq!(a.terrain(&app, 64, 64), 6);
    assert_eq!(b.terrain(&app, -1, -1), 5);
}

#[test]
fn halos_follow_insertion_boundary_edits_movement_and_removal() {
    let mut app = app();
    let size = UVec2::new(3, 2);
    let a = spawn(&mut app, size, IVec2::new(-3, -2), 1);
    assert_eq!(a.terrain(&app, 3, 1), 1);
    let b = spawn(&mut app, size, IVec2::new(0, -2), 2);
    let c = spawn(&mut app, size, IVec2::ZERO, 3);
    assert_eq!(a.terrain(&app, 3, 0), 2);
    assert_eq!(a.terrain(&app, 3, 2), 3);
    assert_eq!(a.terrain(&app, 3, -1), 2);

    let hidden = Some(TileData {
        tileset_index: 7,
        orientation: TileOrientation::MirrorH,
        color: Color::srgb(1., 0., 0.),
        visible: false,
    });
    let mut tiles = app.world_mut().get_mut::<TilemapChunkTileData>(b.entity).unwrap();
    tiles[0] = None;
    tiles[3] = hidden;
    app.update();
    let packed: [u16; 4] = bytemuck::cast(PackedTileData::from(hidden));
    assert_eq!(a.texel(&app, 3, 0), [u16::MAX, 0, 0, 0]);
    assert_eq!(a.texel(&app, 3, 1), packed);
    assert_eq!(c.texel(&app, 0, -1), packed);

    app.world_mut().get_mut::<Transform>(c.entity).unwrap().translation.x -= 3.;
    app.update();
    assert_eq!(a.terrain(&app, 1, 2), 3);
    assert_eq!(b.terrain(&app, 1, 2), 2);
    assert_eq!(b.terrain(&app, -1, 2), 3);

    app.world_mut().despawn(c.entity);
    app.world_mut().despawn(b.entity);
    app.update();
    assert_eq!(a.terrain(&app, 3, 2), 1);
    assert_eq!(a.terrain(&app, 3, 1), 1);
}

#[test]
fn changing_layers_selects_the_correct_overlapping_neighbour() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    let other_layer = BlendedTilemapLayer(1);
    let right = change_layer(&mut app, right.entity, other_layer);
    let other = spawn(&mut app, UVec2::ONE, IVec2::X, 3);
    assert_eq!(left.terrain(&app, 1, 0), 3);
    assert_eq!(right.terrain(&app, -1, 0), 2);

    let left = change_layer(&mut app, left.entity, other_layer);
    assert_eq!(left.terrain(&app, 1, 0), 2);
    assert_eq!(right.terrain(&app, -1, 0), 1);
    assert_eq!(other.terrain(&app, -1, 0), 3);

    let left = change_layer(&mut app, left.entity, BlendedTilemapLayer::default());
    assert_eq!(left.terrain(&app, 1, 0), 3);
    assert_eq!(right.terrain(&app, -1, 0), 2);
    assert_eq!(other.terrain(&app, -1, 0), 1);
}

#[test]
fn only_aligned_chunks_at_the_same_depth_share_tiles() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    for (shift, z, expected) in [(0.5, 0., 1), (0., 0., 2), (0., 1., 1), (0., -0.0, 2)] {
        app.world_mut().get_mut::<Transform>(right.entity).unwrap().translation = Vec3::new(1.5 + shift, 0.5, z);
        app.update();
        assert_eq!(left.terrain(&app, 1, 0), expected, "shift {shift}, depth {z}");
    }
}

#[test]
fn halos_use_propagated_transforms_in_the_same_frame() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    let parent = app.world_mut().spawn(Transform::IDENTITY).id();
    app.world_mut().entity_mut(right.entity).insert(ChildOf(parent));
    app.update();
    assert_eq!(left.terrain(&app, 1, 0), 2);

    // Only the parent moves.
    // Both chunks keep their original local transforms.
    app.world_mut().entity_mut(parent).insert(
        Transform::from_xyz(-32., 12., 0.)
            .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
            .with_scale(Vec3::new(3., 2., 1.)),
    );
    app.update();
    assert_eq!(left.terrain(&app, 1, 0), 1);
    assert_eq!(right.terrain(&app, -1, 0), 2);

    app.world_mut().entity_mut(left.entity).insert(ChildOf(parent));
    app.update();
    assert_eq!(left.terrain(&app, 1, 0), 2);
    assert_eq!(right.terrain(&app, -1, 0), 1);
}

#[test]
fn changing_tilesets_breaks_adjacency_in_both_directions() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    assert_eq!(left.terrain(&app, 1, 0), 2);
    let tileset = app.world_mut().resource_mut::<Assets<Image>>().add(Image::default());
    let chunk = app.world().get::<BlendedTilemapChunk>(right.entity).unwrap().clone();
    app.world_mut()
        .entity_mut(right.entity)
        .insert(BlendedTilemapChunk { tileset, ..chunk });
    let right = update_and_capture(&mut app, right.entity);
    assert_eq!(left.terrain(&app, 1, 0), 1);
    assert_eq!(right.terrain(&app, -1, 0), 2);
}

#[test]
fn mixed_sizes_across_negative_spatial_buckets() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::new(48, 72), IVec2::new(-80, -36), 1);
    spawn(&mut app, UVec2::new(4, 34), IVec2::new(-32, -36), 2);
    spawn(&mut app, UVec2::new(10, 38), IVec2::new(-32, -2), 3);
    for y in 0..72 {
        assert_eq!(left.terrain(&app, 48, y), if y < 34 { 2 } else { 3 }, "row {y}");
    }
}

#[test]
fn missing_quadrant_has_a_consistent_fallback_in_all_three_halos() {
    let mut app = app();
    let size = UVec2::splat(2);
    let southwest = spawn(&mut app, size, IVec2::splat(-2), 1);
    let northwest = spawn(&mut app, size, IVec2::new(-2, 0), 2);
    let northeast = spawn(&mut app, size, IVec2::ZERO, 3);
    // The missing tile at (0, -1) extends the one immediately above it.
    assert_eq!(southwest.terrain(&app, 2, 1), 3);
    assert_eq!(northwest.terrain(&app, 2, -1), 3);
    assert_eq!(northeast.terrain(&app, 0, -1), 3);
    app.world_mut().despawn(northeast.entity);
    app.update();
    assert_eq!(southwest.terrain(&app, 2, 1), 1);
    assert_eq!(northwest.terrain(&app, 2, -1), 1);
}

#[test]
fn narrow_gap_extends_the_same_edge_in_every_chunk() {
    let mut app = app();
    let tall = spawn(&mut app, UVec2::new(1, 3), IVec2::ZERO, 1);
    let above = spawn(&mut app, UVec2::ONE, IVec2::new(1, 2), 3);
    let below = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    let check_gap = |app: &App, expected| {
        assert_eq!(tall.terrain(app, 1, 1), expected);
        assert_eq!(above.terrain(app, 0, -1), expected);
        assert_eq!(below.terrain(app, 0, 1), expected);
    };
    check_gap(&app, 2);
    app.world_mut().get_mut::<TilemapChunkTileData>(below.entity).unwrap()[0] = Some(TileData::from_tileset_index(8));
    app.update();
    check_gap(&app, 8);
    app.world_mut().despawn(below.entity);
    app.update();
    assert_eq!(tall.terrain(&app, 1, 1), 3);
    assert_eq!(above.terrain(&app, 0, -1), 3);
}

#[test]
fn replacing_a_chunk_with_all_zero_texels_updates_its_neighbour() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    assert_eq!(left.terrain(&app, 1, 0), 2);
    // The replacement matches the bytes of a freshly allocated image.
    let chunk = app.world().get::<BlendedTilemapChunk>(right.entity).unwrap().clone();
    app.world_mut().entity_mut(right.entity).insert((
        chunk,
        TilemapChunkTileData(vec![Some(TileData {
            tileset_index: 0,
            visible: false,
            color: Color::NONE,
            ..default()
        })]),
    ));
    let right = update_and_capture(&mut app, right.entity);
    assert_eq!(right.texel(&app, 0, 0), [0; 4]);
    assert_eq!(left.texel(&app, 1, 0), [0; 4]);
}

#[test]
fn simultaneous_edits_match_a_single_map_at_every_edge_and_corner() {
    // Use the example's 16×16 layout, with a distinct terrain ID at every coordinate.
    let mut app = app();
    let mut chunks = Vec::new();
    for y in (0..16).step_by(4) {
        for x in (0..16).step_by(4) {
            let origin = IVec2::new(x, y);
            let chunk = spawn(&mut app, UVec2::splat(4), origin - 8, 0);
            chunks.push((origin, chunk));
        }
    }

    // Edit all sixteen chunks in the same frame.
    for (origin, chunk) in &chunks {
        let mut tiles = app.world_mut().get_mut::<TilemapChunkTileData>(chunk.entity).unwrap();
        for (i, tile) in (0..16).zip(tiles.iter_mut()) {
            let index = (origin.y + i / 4) * 16 + origin.x + i % 4;
            *tile = Some(TileData::from_tileset_index(u16::try_from(index).unwrap()));
        }
    }
    app.update();

    // Only the outer edges of the complete map should repeat their nearest tile.
    for (origin, chunk) in &chunks {
        for y in -1..=4 {
            for x in -1..=4 {
                let column = (origin.x + x).clamp(0, 15);
                let row = (origin.y + y).clamp(0, 15);
                assert_eq!(
                    i32::from(chunk.terrain(&app, x, y)),
                    row * 16 + column,
                    "chunk {origin}, local tile ({x}, {y})"
                );
            }
        }
    }
}
