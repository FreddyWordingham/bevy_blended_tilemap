mod panel;

use bevy::{input::keyboard::KeyboardInput, prelude::*};
use bevy_blended_tilemap::BlendedTilemapSettings;

#[derive(Resource)]
struct Grid {
    tile_size: Vec2,
    map_size: UVec2,
}

#[derive(Resource, Clone, Copy, Default, PartialEq)]
struct Controls {
    settings: BlendedTilemapSettings,
    grid_visible: bool,
    noise_muted: bool,
}

pub struct ControlPlugin {
    pub tile_size: u32,
    pub map_size: u32,
}

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        let update_panel = panel::update.run_if(resource_changed::<Controls>);
        app.insert_resource(Grid {
            tile_size: Vec2::splat(self.tile_size as f32),
            map_size: UVec2::splat(self.map_size),
        })
        .add_systems(Startup, panel::spawn)
        .add_systems(PostStartup, initialize_controls)
        .add_systems(
            Update,
            (read_controls, (apply_settings, update_panel, draw_grid_gizmo)).chain(),
        );
    }
}

fn initialize_controls(mut commands: Commands, chunks: Query<&BlendedTilemapSettings>) {
    commands.insert_resource(Controls {
        settings: chunks.iter().next().copied().unwrap_or_default(),
        ..default()
    });
}

// Round each step so that returning to zero really disables displacement.
fn adjust(value: f32, step: f32, max: f32) -> f32 {
    let rounded = ((value + step) * 100.0).round() / 100.0;
    rounded.clamp(0.0, max)
}

fn read_controls(mut keyboard: MessageReader<KeyboardInput>, mut controls: ResMut<Controls>) {
    let mut next = *controls;
    for key in keyboard.read().filter(|key| key.state.is_pressed()) {
        let settings = &mut next.settings;
        let noise = &mut settings.noise;

        // Holding a key repeats adjustments, but toggles only fire once per press.
        match key.key_code {
            KeyCode::Space if !key.repeat => settings.enabled = !settings.enabled,
            KeyCode::KeyG if !key.repeat => next.grid_visible = !next.grid_visible,
            KeyCode::KeyN if !key.repeat => next.noise_muted = !next.noise_muted,
            KeyCode::Backspace if !key.repeat => next = Controls::default(),
            KeyCode::KeyQ => settings.blend_width = adjust(settings.blend_width, 0.05, 1.0),
            KeyCode::KeyA => settings.blend_width = adjust(settings.blend_width, -0.05, 1.0),
            KeyCode::KeyW => noise.amplitude = adjust(noise.amplitude, 0.01, 0.49),
            KeyCode::KeyS => noise.amplitude = adjust(noise.amplitude, -0.01, 0.49),
            KeyCode::KeyE => noise.frequency = adjust(noise.frequency, 0.1, 64.0),
            KeyCode::KeyD => noise.frequency = adjust(noise.frequency, -0.1, 64.0),
            KeyCode::KeyR => noise.octaves = noise.octaves.saturating_add(1).min(6),
            KeyCode::KeyF => noise.octaves = noise.octaves.saturating_sub(1).max(1),
            KeyCode::KeyT => noise.seed = noise.seed.saturating_add(1),
            KeyCode::KeyH => noise.seed = noise.seed.saturating_sub(1),
            _ => {}
        }
    }
    controls.set_if_neq(next);
}

fn apply_settings(controls: Res<Controls>, mut chunks: Query<&mut BlendedTilemapSettings>) {
    // Mute the rendered noise without losing the user's chosen amplitude.
    let mut settings = controls.settings;
    if controls.noise_muted {
        settings.noise.amplitude = 0.0;
    }

    for mut chunk in &mut chunks {
        if controls.is_changed() || chunk.is_added() {
            chunk.set_if_neq(settings);
        }
    }
}

fn draw_grid_gizmo(mut gizmos: Gizmos, controls: Res<Controls>, grid: Res<Grid>) {
    if controls.grid_visible {
        gizmos
            .grid_2d(Isometry2d::IDENTITY, grid.map_size, grid.tile_size, LinearRgba::gray(0.05))
            .outer_edges();
    }
}
