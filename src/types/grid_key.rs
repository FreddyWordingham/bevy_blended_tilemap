use bevy::prelude::*;

use crate::components::BlendedTilemapLayer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GridKey {
    pub(super) layer: BlendedTilemapLayer,
    pub(super) tileset: AssetId<Image>,
    pub(super) depth: u32,
    pub(super) basis: [u32; 4],
}
