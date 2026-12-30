use bevy::prelude::*;

/// Identifies a group of chunks that can blend together. Layer zero is the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Reflect)]
pub struct BlendedTilemapLayer(pub u32);
