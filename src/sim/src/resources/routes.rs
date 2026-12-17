use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::{RoadDays, RoadEnds};

#[derive(Resource, Debug, Clone, Default)]
pub struct Routes(BTreeMap<(Entity, Entity), u32>);

impl Routes {
    pub fn find(world: &mut World) -> Self {
        let mut routes: BTreeMap<(Entity, Entity), u32> = BTreeMap::new();
        for (ends, days) in world.query::<(&RoadEnds, &RoadDays)>().iter(world) {
            let [a, b] = ends.0;
            routes.insert((a, b), days.0);
            routes.insert((b, a), days.0);
        }

        let mut settlements: Vec<Entity> = routes.keys().map(|&(from, _)| from).collect();
        settlements.dedup();
        for &via in &settlements {
            for &from in &settlements {
                for &to in settlements.iter().filter(|&&to| to != from) {
                    let (Some(there), Some(on)) = (routes.get(&(from, via)), routes.get(&(via, to))) else { continue };
                    let days = there + on;
                    routes.entry((from, to)).and_modify(|d| *d = days.min(*d)).or_insert(days);
                }
            }
        }
        Routes(routes)
    }

    pub fn days(&self, from: Entity, to: Entity) -> Option<u32> {
        self.0.get(&(from, to)).copied()
    }

    pub fn from(&self, from: Entity) -> impl Iterator<Item = (Entity, u32)> + '_ {
        self.0.iter().filter(move |((f, _), _)| *f == from).map(|(&(_, to), &days)| (to, days))
    }
}
