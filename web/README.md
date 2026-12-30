# Island editor

This is a standalone WebAssembly app for [bevy_blended_tilemap](https://github.com/FreddyWordingham/bevy_blended_tilemap).
It uses the library in the parent directory and the same six textures as the native island example.
A browser with WebGL 2 and WebAssembly support is required.

## Run locally

From the repository root, install the target and the CLI version matching `web/Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked --bin wasm-bindgen
```

Build and serve the static site.

```sh
bash web/build.sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory web/dist
```

Open [localhost:8000](http://localhost:8000/).
Select **Compare** to open the [before/after slider](http://localhost:8000/compare.html) in a separate tab.
It uses `docs/before.webp` and `docs/after.webp` and runs without loading Bevy.
The build recreates `web/dist`, which is ignored by Git.
Rebuild after editing a file and reload the page.
Use an HTTP server so the browser can load ES modules and WebAssembly.

## Publish to GitHub Pages

1. In **Settings → Pages → Build and deployment**, select **GitHub Actions** as the source.
2. Push the app and [Pages workflow](../.github/workflows/pages.yml) to `main`.
   If the changes are already on `main`, select **Actions → GitHub Pages → Run workflow** on that branch.
3. Open the deployment URL shown by the workflow when it finishes.

The workflow tests the editor, builds the app, and deploys only the contents of `web/dist`.
Later pushes to `main` that change the app, renderer, atlas or comparison images trigger a fresh build.
All browser assets use relative URLs, so a repository path such as `/bevy_blended_tilemap/` works without extra configuration.

## Explore and edit

- **New island** creates a fresh 40 × 40 map using four octaves of seeded Perlin noise.
  Select **Island seed** in the footer to reproduce a starting map.
  The separate **Noise seed** in the settings only changes the shape of the blended edges.
- Select a material and drag to paint.
  **Fill** replaces connected tiles of the same material.
  **Pick** or a right-click samples a tile.
  Paint with water to remove land.
- Scroll to zoom, middle-drag to pan, or use the toolbar.
  **Fit map** restores the whole view.
- Undo and redo work across paint strokes, fills, and island regeneration.
  The editor keeps the last 100 map changes in memory.
  Reloading starts a new session.
- **Shortcuts** lists the native example bindings and the extra editing keys.
  On narrow screens, switch between the controls using the tabs below the map.

## Implementation

[island.mjs](site/island.mjs) generates terrain from the island seed.
[editor.mjs](site/editor.mjs) handles edits and history in top-down row order.
The browser sends an updated tile buffer or settings across the WebAssembly boundary only when needed.

[The Rust app](src/lib.rs) flips the row order for Bevy and renders sixteen 10 × 10 chunks on a shared layer.
It updates `TilemapChunkTileData` and `BlendedTilemapLayers` in `Update`.
The library's existing shaders and neighbour synchronisation perform all terrain blending.
A transparent overlay draws the optional grid and brush outline.

## Checks

```sh
node --test web/tests/*.test.mjs
cargo fmt --manifest-path web/Cargo.toml -- --check
cargo clippy --manifest-path web/Cargo.toml --locked --target wasm32-unknown-unknown -- -D warnings
```

For a browser smoke test, generate island seed 42 and toggle blending with Space.
Enable the grid with G, then paint across the middle of the map and undo the stroke.
Check that the terrain changes immediately and the borders between chunks remain seamless.
