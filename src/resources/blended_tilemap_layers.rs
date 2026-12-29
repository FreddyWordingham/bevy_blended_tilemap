use bevy::{platform::collections::HashMap, prelude::*};

use crate::types::{BlendedTilemapLayer, BlendedTilemapSettings};

#[derive(Resource, Default)]
pub struct BlendedTilemapLayers {
    settings: HashMap<BlendedTilemapLayer, BlendedTilemapSettings>,
}

impl BlendedTilemapLayers {
    #[must_use]
    pub fn get(&self, layer: BlendedTilemapLayer) -> BlendedTilemapSettings {
        self.settings.get(&layer).copied().unwrap_or_default()
    }

    pub fn get_mut(&mut self, layer: BlendedTilemapLayer) -> &mut BlendedTilemapSettings {
        self.settings.entry(layer).or_default()
    }

    pub fn set(&mut self, layer: BlendedTilemapLayer, settings: BlendedTilemapSettings) {
        self.settings.insert(layer, settings);
    }

    pub fn remove(&mut self, layer: BlendedTilemapLayer) {
        self.settings.remove(&layer);
    }
}
