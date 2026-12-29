# Bevy Blended Tilemap

A [Bevy](https://bevy.org/) plugin that blends 2D terrain textures on the GPU, including across chunk boundaries.

![The same island rendered with square tiles, blended edges, and blended edges with noise](./docs/blending.webp)

Give each tile a terrain index. The shader samples up to four nearby tiles and blends their textures.
A single sand texture can form a straight beach, a curved bay, or a tiny island without the need for additional transition sprites.

## Examples

- [`minimal`](./examples/minimal.rs) blends four solid colors in a 2×2 grid. It creates its textures in memory.
- [`chunked`](./examples/chunked.rs) renders the island above as sixteen 4×4 chunks. Dark lines mark chunk boundaries.

## API

Care has been taken to keep the API consistent with Bevy's existing tilemap system, making it straightforward to integrate and adapt existing tilemaps.

When adapting a Bevy tilemap, replace `TilemapChunk` with `BlendedTilemapChunk` and keep `TilemapChunkTileData` on the same entity.
The `BlendedTilemapPlugin` skips entities that still have `TilemapChunk`.

- `chunk_size` is the number of tiles along each axis. Supply exactly `width * height` entries. Use `None` for an empty cell.
- `tile_display_size` is the size of each tile in world units. It can differ from the source texture size.
- `tileset` is a 2D texture array. The `tileset_index` field of `TileData` selects a zero-based layer. For a different atlas, adjust `columns` and `rows` to match its layout.

To edit a tile at runtime, update `tiles[y * width + x]` through a mutable `TilemapChunkTileData` query.
The plugin refreshes affected chunk borders automatically.

Please see the examples for usage patterns and further guidance.

## Settings

Blending settings are shared by all chunks belonging to the same layer.
The `BlendedTilemapLayers` resource stores the settings for each layer, which can be modified at runtime:

```rust
use bevy::prelude::*;
use bevy_blended_tilemap::prelude::*;

fn configure_ground(mut layers: ResMut<BlendedTilemapLayers>) {
    let ground = layers.get_mut(BlendedTilemapLayer(0));

    ground.blend_width = 0.4;
    ground.noise.seed = 42;
}
```

Unconfigured layers use the default settings.

| Field             | Default | Range        | Effect                                            |
| ----------------- | ------- | ------------ | ------------------------------------------------- |
| `enabled`         | `true`  | `bool`       | Set to `false` to draw the original square tiles. |
| `blend_width`     | `0.30`  | `0.0 – 1.0`  | Higher values soften terrain boundaries.          |
| `noise.amplitude` | `0.20`  | `0.0 – 0.49` | How far noise can move a boundary, in tile units. |
| `noise.frequency` | `1.6`   | `0.0 – 64.0` | Higher values produce smaller features.           |
| `noise.octaves`   | `3`     | `1 – 6`      | More layers of noise add finer detail.            |
| `noise.seed`      | `0`     | `u32`        | Selects a repeatable noise pattern.               |

Noise shifts the boundary while the texture stays in place.
For smooth, regular edges, set `noise.amplitude` to `0.0`.
For sharp, irregular edges, keep noise enabled and set `blend_width` to `0.0`.

## Blending across chunks

Each chunk's `Transform` positions its center.
A 4×4 chunk with 32-unit tiles spans 128 world units, so two adjacent chunks can have centers at `(0, 0)` and `(128, 0)`.

Align neighboring chunks on the same tile grid.
Give them the same tileset handle, tile display size, world-space Z, scale, and rotation.
Assign the same BlendedTilemapLayer to all chunks that should blend together.
These chunks automatically share their blending settings and noise seed.

Supply only the tiles inside each chunk.
The plugin reads adjacent rows, columns, and corners automatically.
Use different `BlendedTilemapLayer` values to keep independent maps from blending together.
The default layer is `BlendedTilemapLayer(0)`.

## Bevy Version Support

| Bevy | Blended Tilemap |
| ---- | --------------- |
| 0.20 | 0.0             |
