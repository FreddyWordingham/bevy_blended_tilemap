//! The web editor owns the input state. Bevy renders it with the same plugin as the native examples.

use std::cell::{Cell, RefCell};

use bevy::{
    camera::ScalingMode,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::{
        ExtractSchedule, RenderApp,
        render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor},
    },
    sprite_render::{TileData, TilemapChunkTileData},
    winit::{EventLoopProxyWrapper, WinitSettings, WinitUserEvent},
};
use bevy_blended_tilemap::prelude::*;
use wasm_bindgen::prelude::*;

const SIDE: usize = 40;
const CHUNK: usize = 10;
const TILE: u32 = 32;
const TERRAINS: u8 = 6;
const GROUND: BlendedTilemapLayer = BlendedTilemapLayer(0);

#[derive(Component)]
struct ChunkTopLeft {
    x: usize,
    y: usize,
}

// DOM events and the Bevy app run on the same browser thread.
// Coalesce changes between frames, and let winit sleep while the map is idle.
thread_local! {
    static TILES: Cell<Option<Vec<u8>>> = const { Cell::new(None) };
    static SETTINGS: Cell<Option<BlendedTilemapSettings>> = const { Cell::new(None) };
    static WAKE: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
    static READY: Cell<bool> = const { Cell::new(false) };
}

fn wake() {
    WAKE.with_borrow(|callback| {
        if let Some(callback) = callback {
            callback();
        }
    });
}

#[wasm_bindgen]
pub fn set_tiles(tiles: Vec<u8>) -> Result<(), JsError> {
    if tiles.len() != SIDE * SIDE || tiles.iter().any(|id| *id >= TERRAINS) {
        return Err(JsError::new("Invalid island dimensions or terrain index"));
    }
    TILES.set(Some(tiles));
    wake();
    Ok(())
}

#[wasm_bindgen]
pub fn configure(enabled: bool, blend_width: f32, amplitude: f32, frequency: f32, octaves: u32, seed: u32) {
    SETTINGS.set(Some(BlendedTilemapSettings {
        enabled,
        blend_width,
        noise: NoiseSettings {
            amplitude,
            frequency,
            octaves,
            seed,
        },
    }));
    wake();
}

#[wasm_bindgen]
pub fn ready() -> bool {
    READY.get()
}

#[wasm_bindgen]
pub fn start() {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                canvas: Some("#map".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }),
        BlendedTilemapPlugin,
    ))
    .add_systems(Startup, setup)
    .add_systems(Update, apply_changes);
    app.sub_app_mut(RenderApp).add_systems(ExtractSchedule, check_pipeline);
    app.run();
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, proxy: Res<EventLoopProxyWrapper>) {
    let proxy = (**proxy).clone();
    WAKE.replace(Some(Box::new(move || {
        let _ = proxy.send_event(WinitUserEvent::WakeUp);
    })));

    let mut atlas = Image::from_buffer(
        include_bytes!("../../assets/atlas.png"),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::default(),
        default(),
    )
    .expect("embedded example atlas");
    atlas
        .reinterpret_stacked_2d_as_array(TERRAINS.into())
        .expect("six stacked textures");
    // wgpu's WebGL backend treats six square layers as a cube map.
    // Append one unused layer so the six original terrain indices sample a 2D array.
    let mut size = atlas.texture_descriptor.size;
    size.depth_or_array_layers += 1;
    atlas.resize(size);
    let tileset = images.add(atlas);
    let extent = (SIDE as u32 * TILE) as f32;
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: extent,
                height: extent,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    for y in (0..SIDE).step_by(CHUNK) {
        for x in (0..SIDE).step_by(CHUNK) {
            let offset = |cell| ((cell + CHUNK / 2) as f32 - SIDE as f32 / 2.) * TILE as f32;
            commands.spawn((
                ChunkTopLeft { x, y },
                BlendedTilemapChunk {
                    tileset: tileset.clone(),
                    tile_display_size: UVec2::splat(TILE),
                    chunk_size: UVec2::splat(CHUNK as u32),
                    ..default()
                },
                Transform::from_xyz(offset(x), -offset(y), 0.0),
                TilemapChunkTileData(vec![None; CHUNK * CHUNK]),
            ));
        }
    }
}

fn apply_changes(
    mut layers: ResMut<BlendedTilemapLayers>,
    mut chunks: Query<(&ChunkTopLeft, &mut TilemapChunkTileData)>,
    mut winit: ResMut<WinitSettings>,
    mut sleeping: Local<bool>,
) {
    if ready() && !*sleeping {
        *winit = WinitSettings::desktop_app();
        *sleeping = true;
    }
    if let Some(settings) = SETTINGS.take() {
        layers.set(GROUND, settings);
    }
    let Some(map) = TILES.take() else { return };
    for (origin, mut chunk) in &mut chunks {
        // The editor counts rows down from the top. Bevy counts up from the bottom.
        for y in 0..CHUNK {
            for x in 0..CHUNK {
                let id = u16::from(map[(origin.y + y) * SIDE + origin.x + x]);
                let i = (CHUNK - 1 - y) * CHUNK + x;
                // Only mark a chunk as changed if it contains an edit.
                if chunk.0[i].is_none_or(|tile| tile.tileset_index != id) {
                    chunk.0[i] = Some(TileData::from_tileset_index(id));
                }
            }
        }
    }
}

fn check_pipeline(cache: Res<PipelineCache>) {
    if !ready() {
        READY.set(cache.pipelines().any(|pipeline| {
            matches!(&pipeline.descriptor, PipelineDescriptor::RenderPipelineDescriptor(d)
                if d.fragment.as_ref().and_then(|f| f.shader.path())
                    .is_some_and(|path| path.path().ends_with("blended_tilemap.wesl")))
                && matches!(pipeline.state, CachedPipelineState::Ok(_))
        }));
    }
}
