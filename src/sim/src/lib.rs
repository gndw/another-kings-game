pub mod components;
pub mod data;
pub mod view;

use bevy_ecs::prelude::*;

pub use data::{DataDef, DataError};
pub use view::MapView;

/// Owns the ECS world. The UI bridge talks only to this type.
pub struct Simulation {
    world: World,
}

impl Simulation {
    pub fn new(map: &DataDef) -> Self {
        let mut world = World::new();
        map.spawn(&mut world);
        Self { world }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn map_view(&mut self) -> MapView {
        MapView::from_world(&mut self.world)
    }
}
