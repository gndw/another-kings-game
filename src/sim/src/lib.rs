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

pub struct Simulation {
    world: World,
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
        tick.add_systems((systems::advancing_date, systems::recording_actions, systems::recording_history).chain());
        Self { world, tick }
    }

    pub fn tick(&mut self) {
        self.tick.run(&mut self.world);
    }

    pub fn clock(&self) -> GameClock {
        *self.world.resource::<GameClock>()
    }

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

    pub fn set_reserve_days(&mut self, settlement_id: &str, days: u32) -> bool {
        let max = self.world.resource::<Calendar>().year_days();
        let Some(keeper) = self.keeper(settlement_id) else { return false };
        self.world.entity_mut(keeper).insert(components::BuildingReserveDays(days.clamp(1, max)));

        self.world.run_system_cached(systems::assessing_demands).expect("assessing demands needs only what every world has");
        true
    }

    pub fn make_agreement(&mut self, from_id: &str, to_id: &str, resource_id: &str, rate: u32, once: bool) -> Option<String> {
        let (from, to) = (self.settlement(from_id)?, self.settlement(to_id)?);
        if from == to {
            return None;
        }
        self.agree(format!("{from_id}>{to_id}:{resource_id}"), from, to, None, resource_id, rate, once)
    }

    pub fn make_export(&mut self, from_id: &str, port_town_id: &str, resource_id: &str, rate: u32, once: bool) -> Option<String> {
        let (from, to) = (self.settlement(from_id)?, self.settlement(port_town_id)?);
        let buildings = self.world.get::<components::SettlementBuildings>(to)?;
        let port = buildings.iter().find(|&b| self.world.get::<components::BuildingPortHold>(b).is_some())?;
        self.agree(format!("{from_id}>{port_town_id}.port:{resource_id}"), from, to, Some(port), resource_id, rate, once)
    }

    fn agree(&mut self, id: String, from: Entity, to: Entity, port: Option<Entity>, resource_id: &str, rate: u32, once: bool) -> Option<String> {
        let mut resources = self.world.query::<(Entity, &components::ResourceId)>();
        let resource = resources.iter(&self.world).find(|(_, id)| id.0 == resource_id).map(|(r, _)| r)?;
        let rate = rate.max(1);
        if !once && self.set_agreement_rate(&id, rate) {
            return Some(id);
        }
        let id = if once { (1..).map(|n| format!("{id}:once{n}")).find(|i| self.agreement(i).is_none())? } else { id };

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

    pub fn set_agreement_rate(&mut self, agreement_id: &str, rate: u32) -> bool {
        let Some(agreement) = self.agreement(agreement_id) else { return false };
        if self.world.get::<components::AgreementOnce>(agreement).is_some() {
            return false;
        }
        self.world.entity_mut(agreement).insert(components::AgreementRate(rate.max(1)));
        true
    }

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

    pub fn action_log(&mut self, land_id: &str, limit: usize) -> Vec<ActionLogEntryView> {
        ActionLogEntryView::of_land(&mut self.world, land_id, limit)
    }

    pub fn building_stats(&mut self, settlement_id: &str, days: u32) -> Vec<BuildingStatsView> {
        BuildingStatsView::of_settlement(&mut self.world, settlement_id, days)
    }

    pub fn all_building_stats(&mut self, days: u32) -> BTreeMap<String, Vec<BuildingStatsView>> {
        let ids: Vec<String> = self.world.query::<&components::SettlementId>().iter(&self.world).map(|id| id.0.clone()).collect();
        ids.into_iter().map(|id| (id.clone(), self.building_stats(&id, days))).collect()
    }

    pub fn trade_view(&mut self) -> TradeView {
        TradeView::of_world(&mut self.world)
    }

    pub fn settlement_rows(&mut self) -> Vec<SettlementRowView> {
        SettlementRowView::all(&mut self.world)
    }
}
