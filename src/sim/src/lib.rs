pub mod components;
pub mod data;
pub mod messages;
pub mod resources;
pub mod systems;
pub mod view;

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

pub use data::{DataDef, DataError, DataSources, StateFiles};
pub use resources::{ActionLog, Calendar, GameClock, GameDate};
pub use view::{ActionLogEntryView, BuildingStatsView, ClockView, ConvoyView, KingdomRowView, LandRowView, MapView, SettlementRowView};

/// Owns the ECS world. The UI bridge talks only to this type.
pub struct Simulation {
    world: World,
    /// The systems run once per tick, that is once per game day.
    tick: Schedule,
}

impl Simulation {
    pub fn new(map: &DataDef) -> Self {
        let mut world = World::new();
        map.spawn(&mut world);
        world.init_resource::<ActionLog>();
        world.init_resource::<Messages<messages::ActionMessage>>();
        // Run by `advancing_date` every day.
        let mut on_day = Schedule::new(systems::OnDay);
        on_day.add_systems(
            (
                systems::sowing_fields,
                systems::feeding_households,
                systems::opening_extra_jobs,
                systems::staffing_buildings,
                systems::measuring_efficiency,
                systems::renewing_logistics,
                systems::rotting_stockpiles,
                systems::stocking_markets,
                // Bevy takes at most 20 systems in one tuple, so these go in pairs.
                (systems::feeding_buildings, systems::supplying_sites).chain(),
                systems::consuming_resources,
                (systems::producing_resources, systems::raising_buildings).chain(),
                systems::driving_convoys,
                systems::assessing_demands,
                systems::stewarding_trade,
                systems::listing_offers,
                systems::trading_kingdoms,
                systems::trading_port,
                systems::collecting_production,
                systems::paying_wages,
                systems::shopping_households,
            )
                .chain(),
        );
        world.add_schedule(on_day);

        // Before the first day, staff the buildings and work out each town's reserves, so the game
        // opens with people at work and day 1's harvest is stored as goods the town needs.
        let mut on_start = Schedule::default();
        on_start.add_systems(
            (
                systems::staffing_buildings,
                systems::measuring_efficiency,
                systems::renewing_logistics,
                systems::assessing_demands,
                systems::listing_offers,
            )
                .chain(),
        );
        on_start.run(&mut world);

        let mut tick = Schedule::default();
        // Every action of the tick (from `OnDay` too) is recorded at its end, and what each building did.
        tick.add_systems((systems::advancing_date, systems::recording_actions, systems::recording_history).chain());
        Self { world, tick }
    }

    /// Advance the game by one day. Called by the shell, as often as the clock's speed says.
    pub fn tick(&mut self) {
        self.tick.run(&mut self.world);
    }

    pub fn clock(&self) -> GameClock {
        *self.world.resource::<GameClock>()
    }

    /// Set the speed in days per second. Only the calendar's speeds are accepted; returns
    /// whether it changed anything. Does not pause or unpause.
    pub fn set_speed(&mut self, speed: u32) -> bool {
        if !self.world.resource::<Calendar>().speeds.contains(&speed) {
            return false;
        }
        self.world.resource_mut::<GameClock>().speed = speed;
        true
    }

    pub fn toggle_pause(&mut self) {
        let mut clock = self.world.resource_mut::<GameClock>();
        clock.paused = !clock.paused;
    }

    /// Order `count` more of a building a settlement already has, each on a construction site of its own. Only
    /// kinds the player can build, and at most `MOST_AT_ONCE`; returns whether they were ordered.
    pub fn build(&mut self, settlement_id: &str, kind_id: &str, count: u32) -> bool {
        use components::*;
        if count == 0 || count > MOST_AT_ONCE {
            return false;
        }
        let mut buildings = self.world.query::<(Entity, &BuildingSettlement, &BuildingOfKind)>();
        let found = buildings.iter(&self.world).find(|(_, settlement, kind)| {
            self.world.get::<SettlementId>(settlement.0).is_some_and(|id| id.0 == settlement_id)
                && self.world.get::<BuildingKindId>(kind.0).is_some_and(|id| id.0 == kind_id)
                && self.world.get::<BuildingKindBuildable>(kind.0).is_some()
        });
        let Some((building, _, kind)) = found else { return false };
        let Some(construction) = self.world.get::<BuildingKindConstruction>(kind.0) else { return false };
        let mut lacks = ConstructionLacks::default();
        for a in &construction.materials {
            *lacks.0.entry(a.resource).or_default() += a.amount;
        }
        for _ in 0..count {
            self.world.spawn((ConstructionOf(building), lacks.clone(), ConstructionWork::default()));
        }
        true
    }

    pub fn clock_view(&self) -> ClockView {
        ClockView::from_world(&self.world)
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

    /// What happened on a land, newest first, at most `limit` entries.
    pub fn action_log(&mut self, land_id: &str, limit: usize) -> Vec<ActionLogEntryView> {
        ActionLogEntryView::of_land(&mut self.world, land_id, limit)
    }

    /// What each building of a settlement did over the last `days` days, at most a year.
    pub fn building_stats(&mut self, settlement_id: &str, days: u32) -> Vec<BuildingStatsView> {
        BuildingStatsView::of_settlement(&mut self.world, settlement_id, days)
    }

    /// The same for every settlement, by its id.
    pub fn all_building_stats(&mut self, days: u32) -> BTreeMap<String, Vec<BuildingStatsView>> {
        let ids: Vec<String> = self.world.query::<&components::SettlementId>().iter(&self.world).map(|id| id.0.clone()).collect();
        ids.into_iter().map(|id| (id.clone(), self.building_stats(&id, days))).collect()
    }

    /// The carts on the road between towns.
    pub fn convoys(&mut self) -> Vec<ConvoyView> {
        ConvoyView::all(&mut self.world)
    }

    pub fn settlement_rows(&mut self) -> Vec<SettlementRowView> {
        SettlementRowView::all(&mut self.world)
    }
}
