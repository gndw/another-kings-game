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
pub use view::{ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, SettlementRowView, LocalUseRefView, StockKeepView, StockPlanView, TownStockView, TradeLinkRefView, TradeView};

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
        world.init_resource::<resources::Orders>();
        world.init_resource::<Messages<messages::ActionMessage>>();
        let mut on_day = Schedule::new(systems::OnDay);
        on_day.add_systems(
            (
                systems::sowing_fields,
                systems::feeding_households,
                systems::staffing_buildings,
                systems::renewing_logistics,
                systems::rotting_stockpiles,
                systems::consuming_resources,
                systems::producing_resources,
                systems::allocating_goods,
                systems::carting_goods,
                systems::shipping_goods,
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
                systems::renewing_logistics,
                systems::assessing_demands,
                systems::allocating_goods,
            )
                .chain(),
        );
        on_start.run(&mut world);

        let mut tick = Schedule::default();
        tick.add_systems((systems::advancing_date, systems::recording_actions, systems::recording_history, systems::recording_trades).chain());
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

    pub fn set_town_stock(&mut self, settlement_id: &str, resource_id: &str, plan: &StockPlanView) -> bool {
        let (Some(settlement), Some(resource)) = (self.settlement(settlement_id), self.resource(resource_id)) else { return false };
        let Some(mut plan) = self.stock_plan(settlement, plan) else { return false };
        plan.untangle();
        let mut own = self.world.get::<components::SettlementStock>(settlement).cloned().unwrap_or_default();
        own.0.insert(resource, plan);
        self.world.entity_mut(settlement).insert(own);
        self.rethink();
        true
    }

    pub fn set_pact(&mut self, kingdom_id: &str, other_id: &str, on: bool) -> bool {
        let (Some(a), Some(b)) = (self.kingdom(kingdom_id), self.kingdom(other_id)) else { return false };
        if a == b {
            return false;
        }
        for (one, other) in [(a, b), (b, a)] {
            let mut pacts = self.world.get::<components::KingdomPacts>(one).cloned().unwrap_or_default();
            if on { pacts.0.insert(other) } else { pacts.0.remove(&other) };
            self.world.entity_mut(one).insert(pacts);
        }
        self.rethink();
        true
    }

    fn rethink(&mut self) {
        self.world.run_system_cached(systems::assessing_demands).expect("assessing demands needs only what every world has");
        self.world.run_system_cached(systems::allocating_goods).expect("allocating goods needs only what every world has");
    }

    fn stock_plan(&mut self, town: Entity, plan: &StockPlanView) -> Option<components::StockPlan> {
        let max = self.world.resource::<Calendar>().year_days();
        let mut blocks = Vec::new();
        for block in &plan.blocks {
            blocks.push(components::StockBlock {
                keep: match block.keep {
                    StockKeepView::Days { days } => components::StockKeep::Days(days.clamp(1, max)),
                    StockKeepView::Amount { amount } => components::StockKeep::Amount(amount.max(1)),
                },
                imports: self.trade_links(town, &block.imports)?,
                exports: self.trade_links(town, &block.exports)?,
                uses: self.local_uses(&block.uses)?,
            });
        }
        Some(components::StockPlan { blocks, shared: self.trade_links(town, &plan.shared)?, shared_uses: self.local_uses(&plan.shared_uses)? })
    }

    fn local_uses(&mut self, uses: &[LocalUseRefView]) -> Option<Vec<components::LocalUse>> {
        let mut list = Vec::new();
        for local in uses {
            let local = match local {
                LocalUseRefView::Households => components::LocalUse::Households,
                LocalUseRefView::Building { building } => {
                    let mut kinds = self.world.query::<(Entity, &components::BuildingKindId)>();
                    components::LocalUse::Building(kinds.iter(&self.world).find(|(_, id)| id.0 == *building).map(|(k, _)| k)?)
                }
            };
            if !list.contains(&local) {
                list.push(local);
            }
        }
        Some(list)
    }

    fn trade_links(&mut self, town: Entity, links: &[TradeLinkRefView]) -> Option<Vec<components::TradeLink>> {
        let mut list = Vec::new();
        for link in links {
            let link = match link {
                TradeLinkRefView::Town { town: id } => components::TradeLink::Town(self.settlement(id)?),
                TradeLinkRefView::Port { town: id } => components::TradeLink::Port(self.settlement(id)?),
            };
            if link != components::TradeLink::Town(town) && !list.contains(&link) {
                list.push(link);
            }
        }
        Some(list)
    }

    fn settlement(&mut self, settlement_id: &str) -> Option<Entity> {
        let mut settlements = self.world.query::<(Entity, &components::SettlementId)>();
        settlements.iter(&self.world).find(|(_, id)| id.0 == settlement_id).map(|(s, _)| s)
    }

    fn kingdom(&mut self, kingdom_id: &str) -> Option<Entity> {
        let mut kingdoms = self.world.query::<(Entity, &components::KingdomId)>();
        kingdoms.iter(&self.world).find(|(_, id)| id.0 == kingdom_id).map(|(k, _)| k)
    }

    fn resource(&mut self, resource_id: &str) -> Option<Entity> {
        let mut resources = self.world.query::<(Entity, &components::ResourceId)>();
        resources.iter(&self.world).find(|(_, id)| id.0 == resource_id).map(|(r, _)| r)
    }

    pub fn town_stocks(&mut self, settlement_id: &str, days: u32) -> Vec<TownStockView> {
        TownStockView::all(&mut self.world, settlement_id, days)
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

    pub fn trade_view(&mut self, kingdom_id: &str, days: u32) -> Option<TradeView> {
        TradeView::of_kingdom(&mut self.world, kingdom_id, days)
    }

    pub fn settlement_rows(&mut self) -> Vec<SettlementRowView> {
        SettlementRowView::all(&mut self.world)
    }
}
