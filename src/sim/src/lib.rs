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
pub use view::{ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, SettlementRowView, TradeView};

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
                systems::carting_goods,
                systems::shipping_exports,
                systems::completing_shipments,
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

    /// Agree that the settlement `from_id` sends `to_id` `rate` of `resource_id` a day (at least 1), or change the rate
    /// of the agreement they already have for it. With `once`, it sends `rate` just once instead, as a shipment of its own
    /// that ends when all of it came. Returns its id; `None` if there are no such two settlements and resource.
    pub fn make_agreement(&mut self, from_id: &str, to_id: &str, resource_id: &str, rate: u32, once: bool) -> Option<String> {
        let (from, to) = (self.settlement(from_id)?, self.settlement(to_id)?);
        if from == to {
            return None;
        }
        self.agree(format!("{from_id}>{to_id}:{resource_id}"), from, to, None, resource_id, rate, once)
    }

    /// Agree that the settlement `from_id` exports `rate` of `resource_id` a day (at least 1) through the port of
    /// `port_town_id`, which may be itself, or change the rate of the export it already has for it; with `once`, just
    /// `rate` once. Returns its id; `None` if there are no such settlements and resource, or no port in that town.
    pub fn make_export(&mut self, from_id: &str, port_town_id: &str, resource_id: &str, rate: u32, once: bool) -> Option<String> {
        let (from, to) = (self.settlement(from_id)?, self.settlement(port_town_id)?);
        let buildings = self.world.get::<components::SettlementBuildings>(to)?;
        let port = buildings.iter().find(|&b| self.world.get::<components::BuildingPortHold>(b).is_some())?;
        self.agree(format!("{from_id}>{port_town_id}.port:{resource_id}"), from, to, Some(port), resource_id, rate, once)
    }

    /// Make the agreement `id` (with `":once<n>"` added for a one-time shipment, the first number free), or change the
    /// rate of the standing one with that id.
    fn agree(&mut self, id: String, from: Entity, to: Entity, port: Option<Entity>, resource_id: &str, rate: u32, once: bool) -> Option<String> {
        let mut resources = self.world.query::<(Entity, &components::ResourceId)>();
        let resource = resources.iter(&self.world).find(|(_, id)| id.0 == resource_id).map(|(r, _)| r)?;
        let rate = rate.max(1);
        if !once && self.set_agreement_rate(&id, rate) {
            return Some(id);
        }
        let id = if once { (1..).map(|n| format!("{id}:once{n}")).find(|i| self.agreement(i).is_none())? } else { id };

        // A one-time shipment owes all of it at once.
        let mut agreement = self.world.spawn((
            components::AgreementId(id.clone()),
            components::AgreementFrom(from),
            components::AgreementTo(to),
            components::AgreementGood(resource),
            components::AgreementRate(rate),
            components::AgreementOwed(if once { rate } else { 0 }),
            components::AgreementDeliveries::default(),
            components::AgreementShortfall::default(),
        ));
        if let Some(port) = port {
            agreement.insert(components::AgreementExport(port));
        }
        if once {
            agreement.insert(components::AgreementOnce { amount: rate, delivered: 0 });
        }
        Some(id)
    }

    /// Change how much an agreement sends a day (at least 1). Returns whether there is such an agreement; a one-time
    /// shipment's amount can't be changed.
    pub fn set_agreement_rate(&mut self, agreement_id: &str, rate: u32) -> bool {
        let Some(agreement) = self.agreement(agreement_id) else { return false };
        if self.world.get::<components::AgreementOnce>(agreement).is_some() {
            return false;
        }
        self.world.entity_mut(agreement).insert(components::AgreementRate(rate.max(1)));
        true
    }

    /// End an agreement. What wagons carry for it still comes in. Returns whether there was such an agreement.
    pub fn end_agreement(&mut self, agreement_id: &str) -> bool {
        let Some(agreement) = self.agreement(agreement_id) else { return false };
        self.world.despawn(agreement)
    }

    fn agreement(&mut self, agreement_id: &str) -> Option<Entity> {
        let mut agreements = self.world.query::<(Entity, &components::AgreementId)>();
        agreements.iter(&self.world).find(|(_, id)| id.0 == agreement_id).map(|(a, _)| a)
    }

    fn settlement(&mut self, settlement_id: &str) -> Option<Entity> {
        let mut settlements = self.world.query::<(Entity, &components::SettlementId)>();
        settlements.iter(&self.world).find(|(_, id)| id.0 == settlement_id).map(|(s, _)| s)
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

    /// Every trade agreement and every wagon.
    pub fn trade_view(&mut self) -> TradeView {
        TradeView::of_world(&mut self.world)
    }

    pub fn settlement_rows(&mut self) -> Vec<SettlementRowView> {
        SettlementRowView::all(&mut self.world)
    }
}
