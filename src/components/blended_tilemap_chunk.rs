use bevy::{
    prelude::*,
    sprite_render::{AlphaMode2d, TilemapChunkTileData},
};

use crate::types::BlendedTilemapLayer;

/// A rectangular grid of terrain tiles centred on the entity's `Transform`.
///
/// Spawn this component with [`TilemapChunkTileData`][data] on the same entity.
/// Bevy supplies `Transform` and `Visibility` automatically.
/// The [`BlendedTilemapPlugin`](crate::BlendedTilemapPlugin) manages the mesh and material.
///
/// # Tile order and editing
///
/// Store exactly `chunk_size.x * chunk_size.y` entries, one per tile.
/// Columns run left to right and rows run bottom to top.
/// The index of `(x, y)` is `y * chunk_size.x + x`.
/// A 3×2 chunk has six entries in this order.
///
/// ```text
/// y = 1    3  4  5
/// y = 0    0  1  2
///          ───────
///      x = 0  1  2
/// ```
///
/// For maps stored top row first, use [`TilemapChunkTileData::from_y_down_tiles`][flip].
/// Set an entry to `None` to leave a hole.
/// Hidden tiles and out-of-range tileset indices also leave holes.
/// Neighbouring terrain cannot fill them.
///
/// Edit `TilemapChunkTileData` in place to paint tiles.
/// The chunk component itself is immutable.
/// To change its size, tileset or layer, insert a replacement component on the same entity.
/// The renderer skips chunks with missing data, a mismatched tile count or zero dimensions until corrected.
///
/// # Joining chunks
///
/// Use the same [`tileset`](Self::tileset) handle, [`layer`](Self::layer) and world-space Z.
/// Align the tile grids so their edges meet.
/// Chunks can have different numbers of tiles as long as the world-space size and orientation of each tile match.
/// A common parent makes it easy to move, rotate or scale the whole map together.
///
/// The plugin reads shared edges and corners automatically.
/// Supply only the tiles inside each chunk.
/// A chunk with `Visibility::Hidden` still contributes to its neighbours.
/// To disconnect it, despawn the entity or add [`Disabled`][disabled].
///
/// This startup system loads six 32×32 textures from `assets/atlas.png`, a 32×192 PNG.
/// Each chunk is four tiles wide, so their centres are 128 units apart.
///
/// ```no_run
/// use bevy::{
///     image::{ImageArrayLayout, ImageLoaderSettings},
///     prelude::*,
///     sprite_render::{TileData, TilemapChunkTileData},
/// };
/// use bevy_blended_tilemap::prelude::*;
///
/// fn spawn_coast(mut commands: Commands, assets: Res<AssetServer>) {
///     let tileset: Handle<Image> = assets
///         .load_builder()
///         .with_settings(|settings: &mut ImageLoaderSettings| {
///             settings.array_layout = Some(ImageArrayLayout::GridCount {
///                 columns: 1,
///                 rows: 6,
///             });
///         })
///         .load("atlas.png");
///
///     for (x, terrain) in [(0.0, 0), (128.0, 1)] {
///         let tile = Some(TileData::from_tileset_index(terrain));
///         commands.spawn((
///             BlendedTilemapChunk {
///                 chunk_size: UVec2::splat(4),
///                 tile_display_size: UVec2::splat(32),
///                 tileset: tileset.clone(),
///                 ..default()
///             },
///             TilemapChunkTileData(vec![tile; 16]),
///             Transform::from_xyz(x, 0.0, 0.0),
///         ));
///     }
/// }
/// ```
///
/// [data]: https://docs.rs/bevy/0.20/bevy/sprite_render/struct.TilemapChunkTileData.html
/// [flip]: https://docs.rs/bevy/0.20/bevy/sprite_render/struct.TilemapChunkTileData.html#method.from_y_down_tiles
/// [disabled]: https://docs.rs/bevy/0.20/bevy/ecs/entity_disabling/struct.Disabled.html
#[derive(Component, Clone, Debug, Default, Reflect, FromTemplate)]
#[reflect(Component, Clone, Debug, Default)]
#[component(immutable)]
#[require(Transform, Visibility)]
pub struct BlendedTilemapChunk {
    /// Number of tile columns (`x`) and rows (`y`), both greater than zero.
    ///
    /// The default is `UVec2::ZERO`.
    /// Set both dimensions before rendering.
    /// Exclude the one-tile border that the plugin maintains for blending.
    /// The padded dimensions (`x + 2`, `y + 2`) must fit the GPU's 2D texture limits.
    pub chunk_size: UVec2,
    /// Width and height of a tile in local units, both greater than zero.
    ///
    /// This is independent of the source image resolution.
    /// For example, a 16×16 texture can cover 32×32 units.
    /// The chunk's unscaled size is [`chunk_size`](Self::chunk_size) multiplied by this value per axis.
    pub tile_display_size: UVec2,
    /// A 2D texture array with one equally sized image per terrain.
    ///
    /// `TileData::tileset_index` selects a zero-based array layer.
    /// When loading a PNG grid, use [`ImageArrayLayout::GridCount`][grid] to split it into at least two equal cells.
    /// Bevy numbers these cells left to right starting at the **top** of the image.
    ///
    /// [grid]: https://docs.rs/bevy/0.20/bevy/image/enum.ImageArrayLayout.html#variant.GridCount
    pub tileset: Handle<Image>,
    /// How the chunk composites its final colour with the scene.
    ///
    /// Use `AlphaMode2d::Opaque` (the default) for solid terrain, `AlphaMode2d::Mask` for a cutout or `AlphaMode2d::Blend` for partial transparency.
    /// The mask threshold applies after tinting and terrain blending.
    /// All modes discard pixels with alpha below `0.001`.
    pub alpha_mode: AlphaMode2d,
    /// Selects shared [blending settings](crate::BlendedTilemapLayers) and limits border sharing to chunks on the same layer.
    ///
    /// Defaults to `BlendedTilemapLayer(0)`.
    /// Set the entity's Z coordinate separately to control depth.
    pub layer: BlendedTilemapLayer,
}

impl BlendedTilemapChunk {
    /// Returns a translation to the centre of `position` in chunk-local space.
    ///
    /// `(0, 0)` is the bottom-left tile.
    /// Coordinates outside the chunk are extrapolated without checking bounds or looking up tile data.
    /// The result has zero Z, identity rotation and unit scale.
    ///
    /// Use the result directly for a child entity.
    /// To obtain a world-space point, apply the chunk's `GlobalTransform`, including any parent transforms.
    ///
    /// ```
    /// use bevy::prelude::*;
    /// use bevy_blended_tilemap::BlendedTilemapChunk;
    ///
    /// let chunk = BlendedTilemapChunk {
    ///     chunk_size: UVec2::new(4, 2),
    ///     tile_display_size: UVec2::new(32, 16),
    ///     ..default()
    /// };
    /// let local = chunk.calculate_tile_transform(UVec2::ZERO);
    /// assert_eq!(local.translation, Vec3::new(-48.0, -8.0, 0.0));
    ///
    /// let global = GlobalTransform::from_xyz(64.0, 16.0, 2.0);
    /// let world = global.transform_point(local.translation);
    /// assert_eq!(world, Vec3::new(16.0, 8.0, 2.0));
    /// ```
    #[must_use]
    pub fn calculate_tile_transform(&self, position: UVec2) -> Transform {
        let size = self.tile_display_size.as_vec2();
        let center = self.chunk_size.as_vec2() * 0.5;
        let offset = (position.as_vec2() + 0.5 - center) * size;
        Transform::from_translation(offset.extend(0.0))
    }

    pub(crate) fn is_valid(&self, data: &TilemapChunkTileData) -> bool {
        self.chunk_size.min_element() > 0
            && self.tile_display_size.min_element() > 0
            && u64::from(self.chunk_size.x) * u64::from(self.chunk_size.y) == data.len() as u64
            && self.chunk_size.checked_mul(self.tile_display_size).is_some()
            && self
                .chunk_size
                .checked_add(UVec2::splat(2))
                .and_then(|p| p.x.checked_mul(p.y))
                .is_some_and(|pixels| i32::try_from(pixels).is_ok())
    }
}
