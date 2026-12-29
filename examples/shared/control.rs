use bevy::prelude::*;
use bevy_blended_tilemap::BlendedTilemapSettings;

#[derive(Resource)]
struct TileSize(pub Vec2);

#[derive(Resource)]
struct MapSize(pub UVec2);

#[derive(Resource)]
struct DrawGridGizmo;

pub struct ControlPlugin {
    pub tile_size: u32,
    pub map_size: u32,
}

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(TileSize(Vec2::splat(self.tile_size as f32)))
            .insert_resource(MapSize(UVec2::splat(self.map_size)))
            .add_systems(Update, (controls, draw_grid_gizmo.run_if(resource_exists::<DrawGridGizmo>)));
    }
}

fn controls(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    draw_gizmo: Option<Res<DrawGridGizmo>>,
    mut settings_q: Query<&mut BlendedTilemapSettings>,
) {
    // Toggle tilemap blending
    if keyboard.just_pressed(KeyCode::Space) {
        for mut settings in &mut settings_q {
            settings.enabled = !settings.enabled;
        }
    }

    // Toggle gizmo drawing
    if keyboard.just_pressed(KeyCode::KeyG) {
        if draw_gizmo.is_some() {
            commands.remove_resource::<DrawGridGizmo>();
        } else {
            commands.insert_resource(DrawGridGizmo);
        }
    }
}

fn draw_grid_gizmo(mut gizmos: Gizmos, tile_size: Res<TileSize>, map_size: Res<MapSize>) {
    gizmos
        .grid_2d(
            Isometry2d::IDENTITY,
            map_size.0,
            tile_size.0,
            // Dark gray
            LinearRgba::gray(0.05),
        )
        .outer_edges();
}
