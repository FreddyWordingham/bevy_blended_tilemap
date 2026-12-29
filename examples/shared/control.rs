use bevy::prelude::*;
use bevy_blended_tilemap::BlendedTilemapSettings;

#[derive(Resource)]
struct TileSize(pub Vec2);

#[derive(Resource)]
struct MapSize(pub UVec2);

#[derive(Resource)]
struct DrawGizmo;

pub struct ControlPlugin {
    pub tile_size: u32,
    pub map_size: u32,
}

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(TileSize(Vec2::splat(self.tile_size as f32)))
            .insert_resource(MapSize(UVec2::splat(self.map_size)))
            .add_systems(Update, (controls, draw_gizmo.run_if(resource_exists::<DrawGizmo>)));
    }
}

fn controls(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    draw_gizmo: Option<Res<DrawGizmo>>,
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
            commands.remove_resource::<DrawGizmo>();
        } else {
            commands.insert_resource(DrawGizmo);
        }
    }
}

fn draw_gizmo(mut gizmos: Gizmos, tile_size: Res<TileSize>, map_size: Res<MapSize>) {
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
