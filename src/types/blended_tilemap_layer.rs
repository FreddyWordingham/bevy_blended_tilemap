use bevy::prelude::*;

/// Identifies chunks that share settings and can blend across their borders.
///
/// Assign this ID to [`BlendedTilemapChunk::layer`](crate::BlendedTilemapChunk::layer) and use the same ID to configure [`BlendedTilemapLayers`](crate::BlendedTilemapLayers).
/// The default is `BlendedTilemapLayer(0)`.
/// Any `u32` is valid, and IDs can be sparse.
///
/// Give independent maps distinct IDs, even if they use the same textures and occupy the same grid.
/// Matching IDs allow border sharing only when the [tile grids also align](crate::BlendedTilemapChunk#joining-chunks).
///
/// The ID has no effect on draw order or camera visibility.
/// Use the entity's transform for depth and Bevy's [`RenderLayers`][cameras] to select which cameras see it.
///
/// [cameras]: https://docs.rs/bevy/0.20/bevy/camera/visibility/struct.RenderLayers.html
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Reflect)]
pub struct BlendedTilemapLayer(
    /// Application-defined key for looking up this layer's settings.
    pub u32,
);
