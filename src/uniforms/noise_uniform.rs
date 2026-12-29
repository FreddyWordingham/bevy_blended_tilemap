use bevy::render::render_resource::ShaderType;

use crate::components::NoiseSettings;

#[derive(ShaderType, Clone, Copy, PartialEq)]
pub(super) struct NoiseUniform {
    seed: u32,
    amplitude: f32,
    frequency: f32,
    octaves: u32,
}

impl NoiseUniform {
    pub(super) fn new(settings: NoiseSettings) -> Self {
        let bounded = |v: f32, max| {
            if v.is_finite() { v.clamp(0.0, max) } else { 0.0 }
        };

        Self {
            seed: settings.seed,
            amplitude: bounded(settings.amplitude, 0.49),
            frequency: bounded(settings.frequency, 64.0),
            octaves: settings.octaves.clamp(1, 6),
        }
    }
}
