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
pub use view::{ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, SettlementRowView};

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
        let routes = resources::Routes::find(&mut world);
        world.insert_resource(routes);
        world.init_resource::<ActionLog>();
        world.init_resource::<Messages<messages::ActionMessage>>();
        // Run by `advancing_date` every day.
        let mut on_day = Schedule::new(systems::OnDay);
        on_day.add_systems(
            (
                systems::sowing_fields,
                systems::feeding_households,
                systems::staffing_buildings,
                systems::measuring_efficiency,
                systems::renewing_logistics,
                systems::rotting_stockpiles,
                systems::consuming_resources,
                systems::producing_resources,
                systems::assessing_demands,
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

    /// Set how many days of its needs a settlement keeps in reserve, from 1 to a year; more or fewer count as
    /// the nearest of those. Returns whether there is such a settlement.
    pub fn set_reserve_days(&mut self, settlement_id: &str, days: u32) -> bool {
        let max = self.world.resource::<Calendar>().year_days();
        let Some(keeper) = self.keeper(settlement_id) else { return false };
        self.world.entity_mut(keeper).insert(components::BuildingReserveDays(days.clamp(1, max)));

        // Work out the reserves again at once, so the change shows while the game is paused too. It moves no goods.
        self.world.run_system_cached(systems::assessing_demands).expect("assessing demands needs only what every world has");
        true
    }

    /// Keep `percent` of a settlement's storehouses for one resource alone, or as much of it as the other resources
    /// leave; 0 keeps none. Returns whether there are such a settlement and resource.
    pub fn set_storage_share(&mut self, settlement_id: &str, resource_id: &str, percent: u32) -> bool {
        let mut resources = self.world.query::<(Entity, &components::ResourceId)>();
        let resource = resources.iter(&self.world).find(|(_, id)| id.0 == resource_id).map(|(r, _)| r);
        let (Some(keeper), Some(resource)) = (self.keeper(settlement_id), resource) else { return false };
        let Some(mut shares) = self.world.get_mut::<components::BuildingStorageShares>(keeper) else { return false };
        shares.set(resource, percent);
        true
    }

    /// The storage building that keeps a settlement's reserves.
    fn keeper(&mut self, settlement_id: &str) -> Option<Entity> {
        let mut settlements = self.world.query::<(&components::SettlementId, &components::SettlementBuildings)>();
        let (_, buildings) = settlements.iter(&self.world).find(|(id, _)| id.0 == settlement_id)?;
        buildings.iter().find(|&b| self.world.get::<components::BuildingReserveDays>(b).is_some())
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

    pub fn settlement_rows(&mut self) -> Vec<SettlementRowView> {
        SettlementRowView::all(&mut self.world)
    }
}
