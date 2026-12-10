pub mod components;
pub mod data;
pub mod view;

use bevy_ecs::prelude::*;

pub use data::{DataDef, DataError, DataSources};
pub use view::{KingdomRowView, LandRowView, MapView, SettlementRowView};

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

    pub fn land_rows(&mut self) -> Vec<LandRowView> {
        LandRowView::all(&mut self.world)
    }

    pub fn kingdom_rows(&mut self) -> Vec<KingdomRowView> {
        KingdomRowView::all(&mut self.world)
    }

    pub fn settlement_rows(&mut self) -> Vec<SettlementRowView> {
        SettlementRowView::all(&mut self.world)
    }
}
