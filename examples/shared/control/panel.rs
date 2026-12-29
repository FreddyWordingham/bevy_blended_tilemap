use bevy::prelude::*;

use super::Controls;

const LABEL: Color = Color::srgb_u8(224, 233, 244);
const KEY: Color = Color::srgb_u8(184, 206, 233);
const VALUE: Color = Color::srgb_u8(123, 231, 199);

#[derive(Component)]
pub(super) enum Readout {
    Blending,
    TileGrid,
    Noise,
    BlendWidth,
    Amplitude,
    Frequency,
    Octaves,
    Seed,
}

pub(super) fn spawn(mut commands: Commands) {
    use Readout::{Amplitude, BlendWidth, Blending, Frequency, Noise, Octaves, Seed, TileGrid};

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(20),
                width: px(320),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(18)),
                row_gap: px(9),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(22, 31, 45)),
        ))
        .with_children(|panel| {
            row(panel, "Space", "Blending", Some(Blending));
            row(panel, "G", "Tile grid", Some(TileGrid));
            row(panel, "N", "Noise", Some(Noise));
            separator(panel);
            row(panel, "Q+  A-", "Blend width", Some(BlendWidth));
            row(panel, "W+  S-", "Amplitude", Some(Amplitude));
            row(panel, "E+  D-", "Frequency", Some(Frequency));
            row(panel, "R+  F-", "Octaves", Some(Octaves));
            row(panel, "T+  H-", "Seed", Some(Seed));
            separator(panel);
            row(panel, "Backspace", "Reset defaults", None);
        });
}

#[allow(clippy::needless_pass_by_value)]
pub(super) fn update(controls: Res<Controls>, mut readouts: Query<(&Readout, &mut Text)>) {
    let settings = controls.settings;
    let noise = settings.noise;
    let on_off = |enabled| if enabled { "On" } else { "Off" };

    for (readout, mut text) in &mut readouts {
        text.0 = match readout {
            Readout::Blending => on_off(settings.enabled).into(),
            Readout::TileGrid => on_off(controls.grid_visible).into(),
            Readout::Noise if controls.noise_muted => "Off".into(),
            Readout::Noise if !settings.enabled || noise.amplitude == 0.0 || noise.frequency == 0.0 => "Paused".into(),
            Readout::Noise => "On".into(),
            Readout::BlendWidth => format!("{:.2}", settings.blend_width),
            Readout::Amplitude => format!("{:.2}", noise.amplitude),
            Readout::Frequency => format!("{:.1}", noise.frequency),
            Readout::Octaves => noise.octaves.to_string(),
            Readout::Seed => noise.seed.to_string(),
        };
    }
}

fn label(text: &str, size: f32, color: Color) -> impl Bundle {
    (Text::new(text), TextFont::from_font_size(size), TextColor(color))
}

fn row(parent: &mut ChildSpawnerCommands, keys: &str, name: &str, value: Option<Readout>) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(12),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(88),
                    height: px(26),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(44, 58, 78)),
                children![label(keys, 14.0, KEY)],
            ));
            row.spawn(label(name, 15.0, LABEL));
            if let Some(readout) = value {
                row.spawn((
                    readout,
                    Node {
                        margin: UiRect::left(Val::Auto),
                        ..default()
                    },
                    label("", 15.0, VALUE),
                ));
            }
        });
}

fn separator(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            height: px(1),
            margin: UiRect::vertical(px(5)),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(58, 73, 94)),
    ));
}
