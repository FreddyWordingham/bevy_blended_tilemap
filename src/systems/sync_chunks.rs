use bevy::{
    ecs::{
        entity::EntityHashSet,
        entity_disabling::Disabled,
        query::{Allow, QueryData},
        system::SystemParam,
    },
    prelude::*,
    sprite_render::{
        TilemapChunk, TilemapChunkMaterial, TilemapChunkMeshCache, TilemapChunkTileData, make_chunk_tile_data_image,
    },
};

use crate::{
    components::{BlendedTilemapChunk, BlendedTilemapLayer, BlendedTilemapSettings},
    materials::BlendedTilemapMaterial,
    resources::{ChunkIndex, DirtyChunks},
    types::{ChunkPlacement, PackedTileBytes},
    uniforms::BlendedTilemapUniform,
};

#[derive(QueryData)]
pub(crate) struct ChunkRow {
    chunk: Ref<'static, BlendedTilemapChunk>,
    tiles: Ref<'static, TilemapChunkTileData>,
    transform: &'static GlobalTransform,
    layer: Option<&'static BlendedTilemapLayer>,
    settings: Option<&'static BlendedTilemapSettings>,
    material: Option<&'static MeshMaterial2d<BlendedTilemapMaterial>>,
    stock_material: Has<MeshMaterial2d<TilemapChunkMaterial>>,
}

type ChunkChangedFilter = (
    With<BlendedTilemapChunk>,
    Or<(
        Added<Disabled>,
        Changed<BlendedTilemapChunk>,
        Changed<TilemapChunk>,
        Changed<TilemapChunkTileData>,
        Changed<GlobalTransform>,
        Changed<BlendedTilemapLayer>,
        Changed<BlendedTilemapSettings>,
    )>,
);

type StaleBevyMaterialFilter = (
    With<BlendedTilemapChunk>,
    Without<TilemapChunk>,
    With<MeshMaterial2d<TilemapChunkMaterial>>,
);

#[derive(SystemParam)]
pub(crate) struct ChunkChanges<'w, 's> {
    changed: Query<'w, 's, Entity, ChunkChangedFilter>,
    stock_tilemap_chunks: Query<'w, 's, (), (With<TilemapChunk>, Allow<Disabled>)>,
    stale_bevy_material: Query<'w, 's, (), StaleBevyMaterialFilter>,
    reenabled: RemovedComponents<'w, 's, Disabled>,
    removed_stock_tilemap_chunks: RemovedComponents<'w, 's, TilemapChunk>,
    blended_chunks: RemovedComponents<'w, 's, BlendedTilemapChunk>,
    tiles: RemovedComponents<'w, 's, TilemapChunkTileData>,
    layers: RemovedComponents<'w, 's, BlendedTilemapLayer>,
    settings: RemovedComponents<'w, 's, BlendedTilemapSettings>,
}

#[derive(SystemParam)]
pub(crate) struct ChunkAssets<'w> {
    cache: ResMut<'w, TilemapChunkMeshCache>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<BlendedTilemapMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

impl ChunkAssets<'_> {
    pub(crate) fn create(
        &mut self,
        chunk: &BlendedTilemapChunk,
        uniform: BlendedTilemapUniform,
    ) -> (Mesh2d, MeshMaterial2d<BlendedTilemapMaterial>) {
        let size = chunk.chunk_size * chunk.tile_display_size;

        let mesh = self
            .cache
            .entry(size)
            .or_insert_with(|| self.meshes.add(Rectangle::from_size(size.as_vec2())));

        let material = self.materials.add(BlendedTilemapMaterial {
            alpha_mode: chunk.alpha_mode,
            tileset: chunk.tileset.clone(),
            tile_data: self.images.add(new_tile_data_image(chunk.chunk_size)),
            params: uniform,
        });

        (Mesh2d(mesh.clone()), MeshMaterial2d(material))
    }
}

pub(crate) fn sync_chunks(
    mut commands: Commands,
    mut chunk_assets: ChunkAssets,
    mut chunk_index: ResMut<ChunkIndex>,
    mut dirty_chunks: ResMut<DirtyChunks>,
    mut chunk_changes: ChunkChanges,
    chunk_q: Query<ChunkRow, Without<TilemapChunk>>,
    mut pending: Local<EntityHashSet>,
) {
    // Collect all potentially affected entities.
    pending.extend(&chunk_changes.changed);

    pending.extend(chunk_changes.reenabled.read());
    pending.extend(chunk_changes.blended_chunks.read());
    pending.extend(chunk_changes.removed_stock_tilemap_chunks.read());
    pending.extend(chunk_changes.tiles.read());
    pending.extend(chunk_changes.layers.read());
    pending.extend(chunk_changes.settings.read());

    for id in pending.drain() {
        // Check that the chunk still exists and is valid.
        let Some(item) = chunk_q.get(id).ok().filter(|item| {
            let valid = item.chunk.is_valid(&item.tiles);

            if !valid {
                warn!(
                    "Ignoring invalid chunk {id} ({:?}, display {:?}, {} entries)",
                    item.chunk.chunk_size,
                    item.chunk.tile_display_size,
                    item.tiles.len(),
                );
            }

            valid
        }) else {
            if chunk_index.remove(id, &mut dirty_chunks.halos)
                && let Ok(mut entity) = commands.get_entity(id)
            {
                entity.remove::<MeshMaterial2d<BlendedTilemapMaterial>>();

                if !chunk_changes.stock_tilemap_chunks.contains(id) {
                    entity.remove::<Mesh2d>();
                }
            }

            if chunk_changes.stale_bevy_material.contains(id) {
                commands.entity(id).remove::<(MeshMaterial2d<TilemapChunkMaterial>, Mesh2d)>();
            }

            continue;
        };

        // Determine whether render assets need creating.
        let old = chunk_index.get(id);

        let recreate = old.is_none() || item.chunk.is_changed() || item.stock_material;

        // Calculate the chunk's world-space placement.
        let placement = ChunkPlacement::new(&item.chunk, item.transform, item.layer.copied().unwrap_or_default());

        // Update the spatial index.
        chunk_index.set(id, placement, &mut dirty_chunks.halos);

        // Calculate shader uniforms.
        let params = BlendedTilemapUniform::new(
            placement.chunk_origin,
            item.settings.copied().unwrap_or_default(),
            item.chunk.alpha_mode,
        );

        // Update an existing material.
        if !recreate && let Some(mut material) = item.material.and_then(|m| chunk_assets.materials.get_mut(&m.0)) {
            if material.params != params {
                material.params = params;
            }

            if item.tiles.is_changed() {
                dirty_chunks.interiors.insert(id);
            }
        } else {
            let mut entity = commands.entity(id);

            if item.stock_material {
                entity.remove::<MeshMaterial2d<TilemapChunkMaterial>>();
            }

            entity.insert(chunk_assets.create(&item.chunk, params));

            dirty_chunks.interiors.insert(id);
            dirty_chunks.halos.insert(id);

            if old == Some(placement) {
                dirty_chunks.halos.extend(chunk_index.neighbours(id).map(|(other, _)| other));
            }
        }
    }
}

fn new_tile_data_image(size: UVec2) -> Image {
    let padded = size + UVec2::splat(2);
    let mut image = make_chunk_tile_data_image(&padded, &[]);
    let pixels = padded.element_product() as usize;
    image.data = Some(vec![0; pixels * size_of::<PackedTileBytes>()]);
    image
}
