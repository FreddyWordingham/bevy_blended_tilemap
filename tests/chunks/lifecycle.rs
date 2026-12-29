//! Exercise plugin scheduling and Bevy's component hooks across frames.

use bevy::{
    ecs::entity_disabling::Disabled,
    prelude::*,
    sprite_render::{TileData, TilemapChunk, TilemapChunkMaterial, TilemapChunkTileData},
};
use bevy_blended_tilemap::prelude::*;

use super::harness::{app, spawn, update_and_capture};

#[test]
fn interior_edits_only_modify_the_owning_image() {
    let mut app = app();
    let size = UVec2::splat(3);
    let left = spawn(&mut app, size, IVec2::ZERO, 1);
    let right = spawn(&mut app, size, IVec2::new(3, 0), 2);
    let mut changes = app.world().resource::<Messages<AssetEvent<Image>>>().get_cursor_current();
    let tile = Some(TileData::from_tileset_index(9));
    app.world_mut().get_mut::<TilemapChunkTileData>(left.entity).unwrap()[4] = tile;
    app.update();
    assert_eq!(left.terrain(&app, 1, 1), 9);
    assert_eq!(right.terrain(&app, -1, 1), 1);
    assert_eq!(
        changes.read(app.world().resource()).copied().collect::<Vec<_>>(),
        [AssetEvent::Modified { id: left.image }]
    );

    // Mark the data as changed without changing its packed bytes.
    app.world_mut().get_mut::<TilemapChunkTileData>(left.entity).unwrap()[4] = tile;
    app.update();
    assert_eq!(changes.read(app.world().resource()).count(), 0);
}

#[test]
fn changing_settings_does_not_rewrite_tile_images() {
    let mut app = app();
    let chunk = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let mut changes = app.world().resource::<Messages<AssetEvent<Image>>>().get_cursor_current();
    let layer = BlendedTilemapLayer(0);
    app.world_mut().resource_mut::<BlendedTilemapLayers>().get_mut(layer).enabled = false;
    app.update();
    assert_eq!(changes.read(app.world().resource()).count(), 0);
    app.world_mut().resource_mut::<BlendedTilemapLayers>().remove(layer);
    app.update();
    assert_eq!(changes.read(app.world().resource()).count(), 0);
    assert_eq!(chunk.terrain(&app, 0, 0), 1);
}

#[test]
fn missing_or_invalid_tile_data_hides_the_chunk_until_repaired() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let id = spawn(&mut app, UVec2::ONE, IVec2::X, 2).entity;
    assert_eq!(left.terrain(&app, 1, 0), 2);
    app.world_mut().get_mut::<TilemapChunkTileData>(id).unwrap().clear();
    app.update();
    assert!(!app.world().entity(id).contains::<Mesh2d>());
    assert_eq!(left.terrain(&app, 1, 0), 1);

    let data = TilemapChunkTileData(vec![Some(TileData::from_tileset_index(4))]);
    app.world_mut().entity_mut(id).insert(data.clone());
    update_and_capture(&mut app, id);
    assert_eq!(left.terrain(&app, 1, 0), 4);
    app.world_mut().entity_mut(id).remove::<TilemapChunkTileData>();
    app.update();
    assert!(!app.world().entity(id).contains::<Mesh2d>());
    assert_eq!(left.terrain(&app, 1, 0), 1);

    app.world_mut().entity_mut(id).insert(data);
    update_and_capture(&mut app, id);
    assert_eq!(left.terrain(&app, 1, 0), 4);
    app.world_mut().entity_mut(id).remove::<BlendedTilemapChunk>();
    app.update();
    assert!(!app.world().entity(id).contains::<Mesh2d>());
    assert_eq!(left.terrain(&app, 1, 0), 1);
}

#[test]
fn zero_dimensions_and_overflowing_display_sizes_are_rejected() {
    let mut app = app();
    for (size, display, count) in [
        (UVec2::X, UVec2::ONE, 0),
        (UVec2::ONE, UVec2::Y, 1),
        (UVec2::new(2, 1), UVec2::new(u32::MAX, 1), 2),
    ] {
        let id = app
            .world_mut()
            .spawn((
                BlendedTilemapChunk {
                    chunk_size: size,
                    tile_display_size: display,
                    ..default()
                },
                TilemapChunkTileData(vec![None; count]),
            ))
            .id();
        app.update();
        assert!(!app.world().entity(id).contains::<Mesh2d>(), "size {size}, display {display}");
    }
    assert!(app.world().resource::<Assets<Image>>().is_empty());
}

#[test]
fn disabling_a_neighbour_extends_then_restores_the_edge() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    assert_eq!(left.terrain(&app, 1, 0), 2);
    app.world_mut().entity_mut(right.entity).insert(Disabled);
    app.update();
    assert_eq!(left.terrain(&app, 1, 0), 1);
    app.world_mut().entity_mut(right.entity).remove::<Disabled>();
    let right = update_and_capture(&mut app, right.entity);
    assert_eq!(left.terrain(&app, 1, 0), 2);
    assert_eq!(right.terrain(&app, -1, 0), 1);
}

fn standard_chunk() -> TilemapChunk {
    TilemapChunk {
        chunk_size: UVec2::ONE,
        tile_display_size: UVec2::ONE,
        ..default()
    }
}

#[track_caller]
fn assert_standard_renderer(app: &App, id: Entity) {
    let entity = app.world().entity(id);
    assert!(entity.contains::<Mesh2d>());
    assert!(entity.contains::<MeshMaterial2d<TilemapChunkMaterial>>());
}

#[test]
fn switching_renderers_releases_the_previous_image_and_restores_the_halo() {
    let mut app = app();
    let left = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1);
    let right = spawn(&mut app, UVec2::ONE, IVec2::X, 2);
    let id = right.entity;
    let blended = app.world().get::<BlendedTilemapChunk>(id).unwrap().clone();
    app.world_mut()
        .entity_mut(id)
        .remove::<BlendedTilemapChunk>()
        .insert(standard_chunk());
    app.update();
    assert_standard_renderer(&app, id);
    assert_eq!(left.terrain(&app, 1, 0), 1);

    // Bevy first releases the old material, then its last strong image handle.
    for _ in 0..3 {
        app.update();
    }
    assert!(!app.world().resource::<Assets<Image>>().contains(right.image));

    app.world_mut().entity_mut(id).remove::<TilemapChunk>().insert(blended);
    let restored = update_and_capture(&mut app, id);
    assert_eq!(restored.terrain(&app, -1, 0), 1);
    assert_eq!(left.terrain(&app, 1, 0), 2);
}

#[test]
fn transient_bevy_chunk_does_not_leave_a_second_material_or_wrong_mesh() {
    let mut app = app();
    let id = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1).entity;
    let mesh = app.world().get::<Mesh2d>(id).unwrap().clone();
    app.world_mut().entity_mut(id).insert(TilemapChunk {
        tile_display_size: UVec2::splat(8),
        ..standard_chunk()
    });
    app.world_mut().entity_mut(id).remove::<TilemapChunk>();
    update_and_capture(&mut app, id);
    assert_eq!(app.world().get::<Mesh2d>(id), Some(&mesh));
}

#[test]
fn switching_to_bevy_and_disabling_keeps_the_bevy_mesh() {
    let mut app = app();
    let id = spawn(&mut app, UVec2::ONE, IVec2::ZERO, 1).entity;
    app.world_mut()
        .entity_mut(id)
        .remove::<BlendedTilemapChunk>()
        .insert((standard_chunk(), Disabled));
    app.update();
    app.world_mut().entity_mut(id).remove::<Disabled>();
    app.update();
    assert_standard_renderer(&app, id);
}

#[test]
fn switching_from_bevy_with_data_arriving_next_frame_hides_old_tiles() {
    let mut app = app();
    let tile = Some(TileData::from_tileset_index(1));
    let id = app
        .world_mut()
        .spawn((standard_chunk(), TilemapChunkTileData(vec![tile])))
        .id();
    app.update();
    assert_standard_renderer(&app, id);
    app.world_mut()
        .entity_mut(id)
        .remove::<TilemapChunk>()
        .insert(BlendedTilemapChunk {
            chunk_size: UVec2::new(2, 1),
            tile_display_size: UVec2::ONE,
            ..default()
        });
    app.update();
    assert!(!app.world().entity(id).contains::<Mesh2d>());
    assert!(!app.world().entity(id).contains::<MeshMaterial2d<TilemapChunkMaterial>>());
    app.world_mut().entity_mut(id).insert(TilemapChunkTileData(vec![tile; 2]));
    let chunk = update_and_capture(&mut app, id);
    assert_eq!(chunk.terrain(&app, 1, 0), 1);
}
