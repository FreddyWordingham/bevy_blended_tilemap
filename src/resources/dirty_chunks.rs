use bevy::{ecs::entity::EntityHashSet, prelude::*};

#[derive(Resource, Default)]
pub(crate) struct DirtyChunks {
    pub(crate) interiors: EntityHashSet,
    pub(crate) halos: EntityHashSet,
}
