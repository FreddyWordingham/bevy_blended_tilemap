# Testing the tilemap

Run `cargo test` from the crate root. The default tests run without a display,
graphics adapter or external assets. The offscreen test needs a native wgpu
adapter and runs only when requested.

| Command | Coverage |
| --- | --- |
| `cargo test --test api` | Tile coordinates, required components, Bevy tile data and layer settings |
| `cargo test --test chunks` | Chunk borders, transforms, edits, invalid data, asset lifetime and renderer changes |
| `cargo test --test shader` | WESL compilation, WGSL validation, uniform layout, blend weights and noise |
| `cargo test --test render -- --ignored --nocapture` | Offscreen pixel comparisons using Bevy's material pipeline |
| `cargo test -- --include-ignored` | All tests, including the GPU test |
| `cargo clippy --all-targets -- -D warnings` | Library, tests and examples |

## Writing a chunk test

Each test gets a fresh Bevy app from [harness.rs](chunks/harness.rs). The
`spawn` helper places the bottom-left corner of a chunk at a grid coordinate,
advances one frame and returns its entity and tile image ID. The helper finds
the newly created image through Bevy's public assets, so create one blended
image per capture.

After editing tile data, transforms or `BlendedTilemapLayers`, call
`app.update()` before reading pixels. When replacing a chunk component, call
`update_and_capture(&mut app, entity)` to get its new image ID. The
`change_layer` helper handles this for changes to the immutable chunk's layer.

Coordinates are local and Y-up. A 3×2 chunk has interior tiles from
`(0, 0)` to `(2, 1)`. Its one-tile border, or halo, includes `(-1, 0)` on the
left, `(3, 0)` on the right and `(3, 2)` at the top-right corner. Use
`terrain` for the tileset index or `texel` for all four packed channels.

## Diagnosing a blank map or a seam

1. Run `cargo test --test chunks` to check mesh creation, tile packing and
   neighbouring borders. The 16×16 grid test compares all 576 padded texels
   with their expected positions in one continuous map.
2. Run `cargo test --test shader` to compile the crate's three WESL modules
   and validate the resulting WGSL with Naga. These tests supply the UV field
   of Bevy's vertex output and check the shader's byte offsets. They execute
   the actual blending and noise functions on the CPU.
3. Run the offscreen test to check the full material pipeline, including
   Bevy's vertex shader and Rust's uniform data. Five 64×64 views compare
   disabled blending with Bevy's renderer, a single chunk with four separate
   chunks, and alpha masking with transparency. Pixel comparisons allow one
   byte of rounding per channel. The test also checks live edits, layer
   overrides, non-finite settings and removal of overrides.
