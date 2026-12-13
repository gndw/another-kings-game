use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::{RoadDays, RoadEnds};

/// The quickest way between every two settlements that roads join, over one road or several. Worked out
/// when the game starts.
#[derive(Resource, Debug, Clone, Default)]
pub struct Routes(BTreeMap<(Entity, Entity), Route>);

#[derive(Debug, Clone)]
pub struct Route {
    /// How many days it takes a cart.
    pub days: u32,
    pub legs: Vec<RouteLeg>,
}

/// One road of a route.
#[derive(Debug, Clone, Copy)]
pub struct RouteLeg {
    pub road: Entity,
    pub days: u32,
    /// Whether it is taken from its first end to its second, the way its path is listed.
    pub is_forwards: bool,
}

impl Routes {
    pub fn find(world: &mut World) -> Self {
        // Every road on its own, both ways.
        let mut routes: BTreeMap<(Entity, Entity), Route> = BTreeMap::new();
        for (road, ends, days) in world.query::<(Entity, &RoadEnds, &RoadDays)>().iter(world) {
            let [a, b] = ends.0;
            for (from, to, is_forwards) in [(a, b, true), (b, a, false)] {
                routes.insert((from, to), Route { days: days.0, legs: vec![RouteLeg { road, days: days.0, is_forwards }] });
            }
        }

        // Then by way of each settlement in turn, wherever that is quicker.
        let mut settlements: Vec<Entity> = routes.keys().map(|&(from, _)| from).collect();
        settlements.dedup();
        for &via in &settlements {
            for &from in &settlements {
                for &to in settlements.iter().filter(|&&to| to != from) {
                    let (Some(there), Some(on)) = (routes.get(&(from, via)), routes.get(&(via, to))) else { continue };
                    let days = there.days + on.days;
                    if routes.get(&(from, to)).is_none_or(|r| days < r.days) {
                        let legs = there.legs.iter().chain(&on.legs).copied().collect();
                        routes.insert((from, to), Route { days, legs });
                    }
                }
            }
        }
        Routes(routes)
    }

    /// The way between two settlements; `None` if no roads join them.
    pub fn between(&self, from: Entity, to: Entity) -> Option<&Route> {
        self.0.get(&(from, to))
    }

    /// How many days it takes to the settlement farthest away.
    pub fn farthest(&self, from: Entity) -> u32 {
        self.0.iter().filter(|((f, _), _)| *f == from).map(|(_, r)| r.days).max().unwrap_or(0)
    }
}

/// How many convoys were ever sent: the last one's `ConvoyId`.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ConvoysSent(pub u32);
