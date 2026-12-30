use bevy::{
    prelude::*,
    render::render_resource::TextureFormat,
    shader::ShaderLoader,
    sprite_render::{TileData, TilemapChunkMaterial, TilemapChunkPlugin, TilemapChunkTileData},
};
use bevy_blended_tilemap::prelude::*;

pub(super) fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<Shader>()
        .register_asset_loader(ShaderLoader)
        .init_asset::<TilemapChunkMaterial>()
        .add_plugins((TilemapChunkPlugin, BlendedTilemapPlugin));
    app
}

/// The image ID is valid until the chunk's render assets are recreated.
/// Keeping only the ID lets Bevy release the image when the chunk is removed.
pub(super) struct TestChunk {
    pub(super) entity: Entity,
    pub(super) image: AssetId<Image>,
}

impl TestChunk {
    /// Local Y-up coordinates, including the one-tile border starting at (-1, -1).
    #[track_caller]
    pub(super) fn texel(&self, app: &App, x: i32, y: i32) -> [u16; 4] {
        let image = app
            .world()
            .resource::<Assets<Image>>()
            .get(self.image)
            .expect("chunk's tile data image should still exist");
        let position = (IVec2::new(x, y) + IVec2::ONE).as_uvec2().extend(0);
        bytemuck::pod_read_unaligned(image.pixel_bytes(position).unwrap())
    }

    #[track_caller]
    pub(super) fn terrain(&self, app: &App, x: i32, y: i32) -> u16 {
        self.texel(app, x, y)[0]
    }
}

/// Advance one frame that creates exactly one blended chunk image.
/// Identify it through Bevy's public assets, independent of entity order and private materials.
#[track_caller]
pub(super) fn update_and_capture(app: &mut App, entity: Entity) -> TestChunk {
    let before: Vec<_> = app.world().resource::<Assets<Image>>().ids().collect();
    app.update();
    let world = app.world();
    let chunk = world.get::<BlendedTilemapChunk>(entity).unwrap();
    let expected = chunk.chunk_size + UVec2::splat(2);
    let images = world.resource::<Assets<Image>>();
    let mut new = images
        .iter()
        .filter(|(id, image)| !before.contains(id) && image.texture_descriptor.format == TextureFormat::Rgba16Uint);
    let (id, image) = new.next().expect("expected a new RGBA16Uint tile data image");
    assert!(new.next().is_none(), "expected only one new tile data image");
    assert_eq!(image.size(), expected);
    assert!(world.entity(entity).contains::<Mesh2d>());
    assert!(!world.entity(entity).contains::<MeshMaterial2d<TilemapChunkMaterial>>());
    TestChunk { entity, image: id }
}

/// Place tiles by their bottom-left grid corner.
/// Display size is one world unit.
#[track_caller]
pub(super) fn spawn(app: &mut App, size: UVec2, origin: IVec2, terrain: u16) -> TestChunk {
    let centre = origin.as_vec2() + size.as_vec2() * 0.5;
    let tile = Some(TileData::from_tileset_index(terrain));
    let entity = app
        .world_mut()
        .spawn((
            BlendedTilemapChunk {
                chunk_size: size,
                tile_display_size: UVec2::ONE,
                ..default()
            },
            TilemapChunkTileData(vec![tile; size.element_product() as usize]),
            Transform::from_translation(centre.extend(0.0)),
        ))
        .id();
    update_and_capture(app, entity)
}

/// Chunks are immutable.
/// Replacing one creates a new image even when its geometry is unchanged.
#[track_caller]
pub(super) fn change_layer(app: &mut App, entity: Entity, layer: BlendedTilemapLayer) -> TestChunk {
    let mut chunk = app.world().get::<BlendedTilemapChunk>(entity).unwrap().clone();
    chunk.layer = layer;
    app.world_mut().entity_mut(entity).insert(chunk);
    update_and_capture(app, entity)
}
