use bevy::{
    asset::AssetMut,
    prelude::*,
    sprite_render::{PackedTileData, TileData, TilemapChunkTileData},
};

use crate::{
    materials::BlendedTilemapMaterial,
    resources::{ChunkIndex, DirtyChunks},
    types::PackedTileBytes,
};

#[allow(clippy::needless_pass_by_value)]
pub(crate) fn update_textures(
    blended_tilemap_materials: Res<Assets<BlendedTilemapMaterial>>,
    chunk_index: Res<ChunkIndex>,
    mut dirty_chunks: ResMut<DirtyChunks>,
    mut images: ResMut<Assets<Image>>,
    chunk_q: Query<(&TilemapChunkTileData, &MeshMaterial2d<BlendedTilemapMaterial>)>,
) {
    let DirtyChunks { interiors, halos } = &mut *dirty_chunks;

    let target = |id| {
        chunk_index.get(id)?;
        let (tiles, handle) = chunk_q.get(id).ok()?;
        let material = blended_tilemap_materials.get(&handle.0)?;
        Some((tiles, material.tile_data.id()))
    };

    // First update the interiors.
    for id in interiors.drain() {
        let Some((data, image)) = target(id) else {
            continue;
        };

        if let Some(mut image) = images.get_mut(image)
            && write_interior(&mut image, data)
        {
            halos.insert(id);
            halos.extend(chunk_index.neighbours(id).map(|(other, _)| other));
        }
    }

    // Then update the halos.
    let mut sources = Vec::new();

    for id in halos.drain() {
        let Some((data, image)) = target(id) else {
            continue;
        };

        sources.clear();

        for (other, offset) in chunk_index.neighbours(id) {
            if let Ok((data, _)) = chunk_q.get(other) {
                sources.push(HaloSource {
                    offset,
                    chunk_size: chunk_index.get(other).unwrap().chunk_size.as_ivec2(),
                    data,
                });
            }
        }

        if let Some(mut image) = images.get_mut(image) {
            write_halo(&mut image, data, &sources);
        }
    }
}

struct HaloSource<'a> {
    offset: IVec2,
    chunk_size: IVec2,
    data: &'a TilemapChunkTileData,
}

fn write_pixel(image: &mut AssetMut<Image>, i: usize, tile: Option<TileData>) -> bool {
    let pixel: PackedTileBytes = bytemuck::cast(PackedTileData::from(tile));
    let range = i * pixel.len()..(i + 1) * pixel.len();
    if image.data.as_ref().unwrap()[range.clone()] == pixel {
        return false;
    }
    image.data.as_mut().unwrap()[range].copy_from_slice(&pixel);
    true
}

fn write_interior(image: &mut AssetMut<Image>, data: &TilemapChunkTileData) -> bool {
    let stride = image.width() as usize;

    let width = stride - 2;
    let height = image.height() as usize - 2;

    let mut boundary_changed = false;
    for (y, row) in data.chunks_exact(width).enumerate() {
        for (x, &tile) in row.iter().enumerate() {
            let index = (y + 1) * stride + x + 1;
            let changed = write_pixel(image, index, tile);
            let boundary = x == 0 || x + 1 == width || y == 0 || y + 1 == height;
            if changed && boundary {
                boundary_changed = true;
            }
        }
    }
    boundary_changed
}

#[expect(clippy::cast_sign_loss, reason = "Tile coordinates are padded or clamped before indexing")]
fn write_halo(image: &mut AssetMut<Image>, data: &TilemapChunkTileData, neighbours: &[HaloSource]) {
    let stride = image.width().cast_signed();
    let size = image.size().as_ivec2() - 2;

    let mut put = |x, y| {
        let tile = halo_tile(IVec2::new(x, y), size, data, neighbours);
        let index = ((y + 1) * stride + x + 1) as usize;
        write_pixel(image, index, tile);
    };

    for x in -1..=size.x {
        put(x, -1);
        put(x, size.y);
    }
    for y in 0..size.y {
        put(-1, y);
        put(size.x, y);
    }
}

#[expect(clippy::cast_sign_loss, reason = "Tile coordinates are padded or clamped before indexing")]
fn halo_tile(p: IVec2, size: IVec2, data: &TilemapChunkTileData, neighbours: &[HaloSource]) -> Option<TileData> {
    let edge = p.clamp(IVec2::ZERO, size - 1);
    let mut nearest = data[(edge.y * size.x + edge.x) as usize];

    // Prefer the nearest tile by Manhattan distance.
    // Resolve ties deterministically so every chunk chooses the same fallback for a missing tile.
    // Prefer candidates in the same column.
    let rank = |d: IVec2| (d.abs().element_sum(), d.x.abs(), d.y, d.x);

    let mut best = rank(edge - p);
    for source in neighbours {
        let local = p - source.offset;

        let q = local.clamp(IVec2::ZERO, source.chunk_size - 1);
        let i = (q.y * source.chunk_size.x + q.x) as usize;

        if local == q {
            return source.data[i];
        }

        let delta = q - local;
        if delta.abs().max_element() <= 1 && rank(delta) < best {
            nearest = source.data[i];
            best = rank(delta);
        }
    }

    nearest
}
