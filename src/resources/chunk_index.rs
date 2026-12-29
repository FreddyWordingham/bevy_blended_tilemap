use bevy::{
    ecs::entity::{EntityHashMap, EntityHashSet},
    platform::collections::HashMap,
    prelude::*,
};

use crate::types::{ChunkPlacement, GridKey};

#[derive(Resource, Default)]
pub(crate) struct ChunkIndex {
    placements: EntityHashMap<ChunkPlacement>,
    buckets: HashMap<(GridKey, IVec2), Vec<Entity>>,
}

impl ChunkIndex {
    pub(crate) fn get(&self, ent: Entity) -> Option<ChunkPlacement> {
        self.placements.get(&ent).copied()
    }

    pub(crate) fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.placements.keys().copied()
    }

    pub(crate) fn neighbours(&self, ent: Entity) -> impl Iterator<Item = (Entity, IVec2)> + '_ {
        let here = self.placements[&ent];

        // Search beyond directly adjacent chunks so that missing one-tile gaps can use a consistent fallback across neighboring halos.
        // Allow a small tolerance for floating-point transform propagation.
        let bounds = here.buckets(2.001);

        iter_cells(bounds).flat_map(move |cell| {
            self.buckets
                .get(&(here.grid_key, cell))
                .into_iter()
                .flatten()
                .filter_map(move |&id| {
                    let other = self.placements[&id];

                    let first_common_bucket = bounds.0.max(other.buckets(0.0).0);

                    if id == ent || cell != first_common_bucket {
                        return None;
                    }

                    here.source_offset(other).map(|offset| (id, offset))
                })
        })
    }

    pub(crate) fn remove(&mut self, ent: Entity, dirty: &mut EntityHashSet) -> bool {
        let Some(old) = self.get(ent) else {
            return false;
        };

        dirty.extend(self.neighbours(ent).map(|(id, _)| id));

        self.placements.remove(&ent);

        for cell in iter_cells(old.buckets(0.0)) {
            let key = (old.grid_key, cell);

            let bucket = self.buckets.get_mut(&key).unwrap();

            bucket.retain(|&id| id != ent);

            if bucket.is_empty() {
                self.buckets.remove(&key);
            }
        }

        true
    }

    pub(crate) fn set(&mut self, ent: Entity, new: ChunkPlacement, dirty: &mut EntityHashSet) {
        if self.get(ent) == Some(new) {
            return;
        }

        self.remove(ent, dirty);

        self.placements.insert(ent, new);

        for cell in iter_cells(new.buckets(0.0)) {
            self.buckets.entry((new.grid_key, cell)).or_default().push(ent);
        }

        dirty.insert(ent);

        dirty.extend(self.neighbours(ent).map(|(id, _)| id));
    }
}

fn iter_cells((min, max): (IVec2, IVec2)) -> impl Iterator<Item = IVec2> {
    (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
}
