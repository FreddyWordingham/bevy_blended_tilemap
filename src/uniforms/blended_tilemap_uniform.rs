use bevy::{prelude::*, render::render_resource::ShaderType, sprite_render::AlphaMode2d};

use crate::{components::BlendedTilemapSettings, uniforms::NoiseUniform};

#[derive(ShaderType, Clone, Copy, PartialEq)]
pub(crate) struct BlendedTilemapUniform {
    chunk_origin: Vec2,
    blend_width: f32,
    noise: NoiseUniform,
    alpha_cutoff: f32,
}

impl BlendedTilemapUniform {
    pub(crate) fn new(chunk_origin: Vec2, settings: BlendedTilemapSettings, alpha_cutoff: AlphaMode2d) -> Self {
        let bounded = |v: f32, max| {
            if v.is_finite() { v.clamp(0.0, max) } else { 0.0 }
        };

        Self {
            chunk_origin,
            blend_width: if settings.enabled {
                bounded(settings.blend_width, 1.0)
            } else {
                -1.0
            },
            noise: NoiseUniform::new(settings.noise),
            alpha_cutoff: match alpha_cutoff {
                AlphaMode2d::Mask(threshold) => bounded(threshold, 1.0),
                _ => -1.0,
            },
        }
    }
}
