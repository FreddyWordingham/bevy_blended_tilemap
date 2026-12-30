//! Run with `cargo test --test render -- --ignored` on a native wgpu adapter.
//! All comparisons use the same device and a single headless Bevy app.

#![cfg(not(target_arch = "wasm32"))]

use std::{array, mem, time::Duration};

use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::{
        RenderPlugin,
        gpu_readback::{Readback, ReadbackComplete},
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::{Extent3d, PollType, TextureDimension, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::Tonemapping,
    },
    sprite_render::{AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData},
    window::ExitCondition,
    winit::WinitPlugin,
};
use bevy_blended_tilemap::prelude::*;

// Camera masks isolate the views.
// Distinct tilemap layers isolate neighbours and settings.
const DISABLED: BlendedTilemapLayer = BlendedTilemapLayer(1);
const WHOLE: BlendedTilemapLayer = BlendedTilemapLayer(2);
const SPLIT: BlendedTilemapLayer = BlendedTilemapLayer(3);
const ALPHA: BlendedTilemapLayer = BlendedTilemapLayer(4);

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

// The five views are stock, disabled, whole, split, and alpha, in that order.
// A 64-pixel RGBA row needs no GPU padding.
#[derive(Resource, Default)]
struct Frames([Vec<u8>; 5]);

#[derive(Resource, Clone, Copy)]
struct Junction {
    whole: Entity,
    split: [Entity; 4],
}

impl Junction {
    fn change_bottom_left(self, app: &mut App, terrain: u16) {
        for id in [self.whole, self.split[0]] {
            app.world_mut().get_mut::<TilemapChunkTileData>(id).unwrap()[0] = Some(TileData::from_tileset_index(terrain));
        }
    }
}

fn set_junction_settings(app: &mut App, settings: BlendedTilemapSettings) {
    let mut layers = app.world_mut().resource_mut::<BlendedTilemapLayers>();
    for layer in [WHOLE, SPLIT] {
        layers.set(layer, settings);
    }
}

fn cameras(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    for layer in 0..5 {
        let mut target = Image::new_target_texture(64, 64, TextureFormat::Rgba8UnormSrgb, None);
        target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let image = images.add(target);
        commands
            .spawn((
                Camera2d,
                Msaa::Off,
                Tonemapping::None,
                RenderLayers::layer(layer),
                RenderTarget::from(image.clone()),
                Readback::texture(image),
            ))
            .observe(move |event: On<ReadbackComplete>, mut frames: ResMut<Frames>| {
                frames.0[layer].clone_from(&event.data);
            });
    }
}

fn terrain(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut layers: ResMut<BlendedTilemapLayers>) {
    layers.get_mut(DISABLED).enabled = false;
    layers.get_mut(ALPHA).noise.amplitude = 0.0;

    // Four solid layers plus an asymmetric fifth to expose UV mistakes.
    let colors = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255]];
    let texels = colors.into_iter().flat_map(|c| [c; 4]).chain(colors).flatten().collect();
    let tileset = images.add(Image::new(
        Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 5,
        },
        TextureDimension::D2,
        texels,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ));
    let chunk_size = UVec2::splat(2);
    let tile_display_size = UVec2::splat(32);
    let chunk = BlendedTilemapChunk {
        chunk_size,
        tile_display_size,
        tileset,
        ..default()
    };
    spawn_comparison(&mut commands, &chunk);
    spawn_alpha(&mut commands, &chunk);
    spawn_junction(&mut commands, chunk);
}

fn spawn_comparison(commands: &mut Commands, chunk: &BlendedTilemapChunk) {
    let details = TilemapChunkTileData(vec![
        Some(TileData {
            tileset_index: 4,
            orientation: TileOrientation::Rotate90,
            color: Color::srgb(0.5, 0.8, 0.7),
            ..default()
        }),
        Some(TileData {
            tileset_index: 4,
            orientation: TileOrientation::MirrorH,
            ..default()
        }),
        Some(TileData {
            visible: false,
            ..default()
        }),
        None,
    ]);
    commands.spawn((
        TilemapChunk {
            chunk_size: chunk.chunk_size,
            tile_display_size: chunk.tile_display_size,
            tileset: chunk.tileset.clone(),
            ..default()
        },
        details.clone(),
        RenderLayers::layer(0),
    ));
    commands.spawn((
        BlendedTilemapChunk {
            layer: DISABLED,
            ..chunk.clone()
        },
        details,
        RenderLayers::layer(1),
    ));
}

fn spawn_alpha(commands: &mut Commands, chunk: &BlendedTilemapChunk) {
    // Test both alpha phases against black, away from transition regions.
    let white = |alpha| {
        Some(TileData {
            tileset_index: 3,
            color: Color::srgba(1., 1., 1., alpha),
            ..default()
        })
    };
    for (x, alpha_mode) in [(-16., AlphaMode2d::Mask(0.5)), (16., AlphaMode2d::Blend)] {
        commands.spawn((
            BlendedTilemapChunk {
                chunk_size: UVec2::new(1, 2),
                alpha_mode,
                layer: ALPHA,
                ..chunk.clone()
            },
            TilemapChunkTileData(vec![white(0.75), white(0.25)]),
            Transform::from_xyz(x, 0., 0.),
            RenderLayers::layer(4),
        ));
    }
}

fn spawn_junction(commands: &mut Commands, chunk: BlendedTilemapChunk) {
    // Compare a four-way junction with the same scene split at both axes.
    let tiles: Vec<_> = (0..4).map(|i| Some(TileData::from_tileset_index(i))).collect();
    let split = array::from_fn(|index| {
        let position = [UVec2::ZERO, UVec2::X, UVec2::Y, UVec2::ONE][index];
        let center = chunk.calculate_tile_transform(position);
        commands
            .spawn((
                BlendedTilemapChunk {
                    chunk_size: UVec2::ONE,
                    layer: SPLIT,
                    ..chunk.clone()
                },
                TilemapChunkTileData(vec![tiles[index]]),
                center,
                RenderLayers::layer(3),
            ))
            .id()
    });
    let whole = commands
        .spawn((
            BlendedTilemapChunk { layer: WHOLE, ..chunk },
            TilemapChunkTileData(tiles),
            RenderLayers::layer(2),
        ))
        .id();
    commands.insert_resource(Junction { whole, split });
}

fn rgb(frame: &[u8], x: usize, y: usize) -> &[u8] {
    let offset = 4 * (y * 64 + x);
    &frame[offset..offset + 3]
}

fn assert_match(a: &[u8], b: &[u8], label: &str) {
    assert_eq!(a.len(), b.len(), "{label} image sizes differ");
    for (i, (&left, &right)) in a.iter().zip(b).enumerate() {
        assert!(
            left.abs_diff(right) <= 1,
            "{label} at ({}, {}), channel {}: {left} vs {right}",
            i / 4 % 64,
            i / 256,
            i % 4
        );
    }
}

// In linear light an even mix of red and green encodes to about (188, 188, 0).
fn blended_edge(frame: &[u8]) -> bool {
    (16..48).any(|x| {
        let pixel = rgb(frame, x, 56);
        u16::from(pixel[0]) + u16::from(pixel[1]) > 330
    })
}

// A readback can still represent the frame before an edit.
// Require both layouts to show the new state and all four tiles before comparing images.
fn render(app: &mut App, phase: &str, bottom_left: [u8; 3], ready: impl Fn(&[u8]) -> bool) -> Frames {
    for _ in 0..120 {
        app.update();
        app.world()
            .resource::<RenderDevice>()
            .poll(PollType::Wait {
                submission_index: None,
                timeout: Some(Duration::from_secs(10)),
            })
            .unwrap_or_else(|error| panic!("{phase} GPU poll failed: {error:?}"));
        let mut frames = app.world_mut().resource_mut::<Frames>();
        let [stock, disabled, whole, split, alpha] = &frames.0;
        if frames.0.iter().all(|f| f.len() == 64 * 64 * 4 && rgb(f, 8, 56) != [0; 3])
            && [whole, split].into_iter().all(|f| {
                rgb(f, 16, 48) == bottom_left
                    && rgb(f, 48, 48) == [0, 255, 0]
                    && rgb(f, 16, 16) == BLUE
                    && rgb(f, 48, 16) == [255; 3]
                    && ready(f)
            })
            && rgb(alpha, 48, 16) != [0; 3]
            && rgb(alpha, 16, 48) != [0; 3]
        {
            assert_match(stock, disabled, "disabled vs stock");
            assert_match(whole, split, phase);
            return mem::take(&mut *frames);
        }
    }
    let views = app
        .world()
        .resource::<Frames>()
        .0
        .each_ref()
        .map(|frame| (frame.len() == 64 * 64 * 4).then(|| rgb(frame, 16, 48)));
    panic!(
        "{phase} did not reach the expected state in 120 frames. \
         Bottom-left RGB for stock, disabled, whole, split, alpha is {views:?}. \
         Check shader errors above."
    );
}

fn offscreen_app() -> App {
    let mut app = App::new();
    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..default()
        })
        .set(RenderPlugin {
            synchronous_pipeline_compilation: true,
            ..default()
        })
        .set(ImagePlugin::default_nearest())
        .disable::<WinitPlugin>();
    if plugins.contains::<PipelinedRenderingPlugin>() {
        plugins = plugins.disable::<PipelinedRenderingPlugin>();
    }
    app.add_plugins(plugins)
        .add_plugins(BlendedTilemapPlugin)
        .insert_resource(ClearColor(Color::BLACK))
        .init_resource::<Frames>()
        .add_systems(Startup, (cameras, terrain));
    app.finish();
    app.cleanup();
    app
}

#[test]
#[ignore = "requires a native wgpu adapter"]
fn stock_parity_and_seamless_four_way_blending() {
    let mut app = offscreen_app();
    let Frames([_, disabled, whole, _, alpha]) = render(&mut app, "initial junction", RED, |_| true);
    assert_eq!(rgb(&alpha, 16, 16), [0; 3]);
    assert_eq!(rgb(&alpha, 16, 48), [255; 3]);
    // A quarter-white blend over black in linear light is about 137 in sRGB.
    assert!(rgb(&alpha, 48, 16).iter().all(|value| value.abs_diff(137) <= 2));
    assert_eq!(rgb(&disabled, 8, 8), [0; 3]);
    assert_eq!(rgb(&disabled, 56, 8), [0; 3]);
    assert!(blended_edge(&whole), "no linear-light transition between red and green");

    // Turn the bottom-left tile blue, exercising all three adjacent halos.
    let junction = *app.world().resource::<Junction>();
    junction.change_bottom_left(&mut app, 2);
    render(&mut app, "three-way junction after editing", BLUE, |_| true);

    // Restore the original data with a different seed and recheck continuity.
    junction.change_bottom_left(&mut app, 0);
    for layer in [WHOLE, SPLIT] {
        app.world_mut()
            .resource_mut::<BlendedTilemapLayers>()
            .get_mut(layer)
            .noise
            .seed = 17;
    }
    render(&mut app, "new noise seed", RED, |frame| {
        blended_edge(frame) && frame.iter().zip(&whole).any(|(a, b)| a.abs_diff(*b) > 1)
    });

    set_junction_settings(
        &mut app,
        BlendedTilemapSettings {
            enabled: false,
            ..default()
        },
    );
    let Frames([_, _, square, _, _]) = render(&mut app, "blending disabled", RED, |frame| {
        rgb(frame, 31, 56) == RED && rgb(frame, 32, 56) == [0, 255, 0] && !blended_edge(frame)
    });

    set_junction_settings(
        &mut app,
        BlendedTilemapSettings {
            noise: NoiseSettings {
                amplitude: 0.,
                ..default()
            },
            ..default()
        },
    );
    let Frames([_, _, straight, _, _]) = render(&mut app, "noise disabled", RED, blended_edge);
    assert!(straight != whole, "disabling noise should change the boundary");
    for y in 49..64 {
        assert_eq!(rgb(&straight, 31, y), rgb(&straight, 31, 48));
    }

    // The uniform sanitises non-finite settings to zero.
    // Distinct terrains with zero width and no displacement should reproduce the original square tiles.
    set_junction_settings(
        &mut app,
        BlendedTilemapSettings {
            blend_width: f32::NAN,
            noise: NoiseSettings {
                amplitude: f32::INFINITY,
                ..default()
            },
            ..default()
        },
    );
    let Frames([_, _, sanitized, _, _]) = render(&mut app, "non-finite settings", RED, |frame| !blended_edge(frame));
    assert_match(&sanitized, &square, "non-finite settings vs square tiles");

    for layer in [WHOLE, SPLIT] {
        app.world_mut().resource_mut::<BlendedTilemapLayers>().remove(layer);
    }
    render(&mut app, "default settings restored", RED, |frame| {
        frame.iter().zip(&whole).all(|(a, b)| a.abs_diff(*b) <= 1)
    });
}
