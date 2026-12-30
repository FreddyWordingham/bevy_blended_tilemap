use bevy::{platform::collections::HashMap, prelude::*};

use crate::types::{BlendedTilemapLayer, BlendedTilemapSettings};

/// Stores one set of blending parameters per [`BlendedTilemapLayer`].
///
/// [`BlendedTilemapPlugin`](crate::BlendedTilemapPlugin) initialises this resource.
/// A layer needs no registration.
/// Until you configure it, its chunks use [`BlendedTilemapSettings::default`].
///
/// Use [`get_mut`](Self::get_mut) to edit individual fields, [`set`](Self::set) to replace a configuration and [`remove`](Self::remove) to restore the defaults.
/// Changes apply to existing and newly spawned chunks.
/// Tile data and chunk components can stay in place.
///
/// # Changing a layer at runtime
///
/// Register this system in `Update` to toggle blending on the ground layer without losing its width or noise settings.
///
/// ```
/// use bevy::prelude::*;
/// use bevy_blended_tilemap::prelude::*;
///
/// const GROUND: BlendedTilemapLayer = BlendedTilemapLayer(0);
///
/// fn toggle_ground(keys: Res<ButtonInput<KeyCode>>, mut layers: ResMut<BlendedTilemapLayers>) {
///     if keys.just_pressed(KeyCode::Space) {
///         let ground = layers.get_mut(GROUND);
///         ground.enabled = !ground.enabled;
///     }
/// }
/// ```
#[derive(Resource, Default)]
pub struct BlendedTilemapLayers {
    settings: HashMap<BlendedTilemapLayer, BlendedTilemapSettings>,
}

impl BlendedTilemapLayers {
    /// Returns a copy of the layer's settings, or the defaults if none are stored.
    ///
    /// Reading a layer does not insert an entry.
    /// Changes to the returned copy take effect only if you write it back with [`set`](Self::set).
    #[must_use]
    pub fn get(&self, layer: BlendedTilemapLayer) -> BlendedTilemapSettings {
        self.settings.get(&layer).copied().unwrap_or_default()
    }

    /// Borrows the layer's settings for editing, inserting defaults on first use.
    ///
    /// Fields you leave untouched keep their current values.
    /// When accessing the resource through `ResMut`, use [`get`](Self::get) for read-only access to avoid triggering Bevy's change detection.
    pub fn get_mut(&mut self, layer: BlendedTilemapLayer) -> &mut BlendedTilemapSettings {
        self.settings.entry(layer).or_default()
    }

    /// Stores a complete configuration, replacing any previous settings for `layer`.
    ///
    /// Copy another layer's settings to start with the same appearance while keeping the two layers independent.
    ///
    /// ```
    /// use bevy_blended_tilemap::prelude::*;
    ///
    /// let mut layers = BlendedTilemapLayers::default();
    /// let ground = BlendedTilemapLayer(0);
    /// let islands = BlendedTilemapLayer(1);
    ///
    /// layers.get_mut(ground).noise.seed = 42;
    /// layers.set(islands, layers.get(ground));
    /// layers.get_mut(islands).noise.seed = 7;
    /// assert_eq!(layers.get(ground).noise.seed, 42);
    /// ```
    pub fn set(&mut self, layer: BlendedTilemapLayer, settings: BlendedTilemapSettings) {
        self.settings.insert(layer, settings);
    }

    /// Restores default settings for `layer` by removing its stored configuration.
    ///
    /// Chunks keep their layer ID and continue sharing borders with the same neighbours.
    /// Removing an unconfigured layer has no effect.
    pub fn remove(&mut self, layer: BlendedTilemapLayer) {
        self.settings.remove(&layer);
    }
}
