use bevy::{platform::collections::HashMap, prelude::*};

use crate::types::{BlendedTilemapLayer, BlendedTilemapSettings};

/// Blending settings shared by all chunks on each tilemap layer.
#[derive(Resource, Default)]
pub struct BlendedTilemapLayers {
    settings: HashMap<BlendedTilemapLayer, BlendedTilemapSettings>,
}

impl BlendedTilemapLayers {
    /// Returns a copy of the layer's settings or the defaults if unconfigured.
    #[must_use]
    pub fn get(&self, layer: BlendedTilemapLayer) -> BlendedTilemapSettings {
        self.settings.get(&layer).copied().unwrap_or_default()
    }

    /// Returns the layer's settings for editing, inserting defaults if needed.
    pub fn get_mut(&mut self, layer: BlendedTilemapLayer) -> &mut BlendedTilemapSettings {
        self.settings.entry(layer).or_default()
    }

    /// Replaces the settings for every chunk on this layer.
    pub fn set(&mut self, layer: BlendedTilemapLayer, settings: BlendedTilemapSettings) {
        self.settings.insert(layer, settings);
    }

    /// Removes the layer's overrides so its chunks use the defaults again.
    pub fn remove(&mut self, layer: BlendedTilemapLayer) {
        self.settings.remove(&layer);
    }
}
