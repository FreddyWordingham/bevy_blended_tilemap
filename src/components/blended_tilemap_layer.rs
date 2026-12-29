use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default, PartialEq, Hash)]
pub struct BlendedTilemapLayer(pub u32);
