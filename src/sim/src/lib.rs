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
pub use view::{ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, ResourceRulesView, RuleView, SettlementRowView, TownTradeView, TradeView};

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

    pub fn set_town_rules(&mut self, settlement_id: &str, resource_id: &str, rules: &[RuleView]) -> bool {
        let (Some(settlement), Some(resource)) = (self.settlement(settlement_id), self.resource(resource_id)) else { return false };
        let Some(mut rules) = self.stock_rules(rules) else { return false };
        components::StockRule::untangle(&mut rules);
        let mut own = self.world.get::<components::SettlementRules>(settlement).cloned().unwrap_or_default();
        own.0.insert(resource, rules);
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

    fn stock_rules(&mut self, rules: &[RuleView]) -> Option<Vec<components::StockRule>> {
        let max = self.world.resource::<Calendar>().year_days();
        rules
            .iter()
            .map(|r| {
                Some(match r {
                    RuleView::Reserve { days, import_from, buy_from, buy_at } => components::StockRule::Reserve {
                        days: (*days).clamp(1, max),
                        import_from: self.settlements(import_from)?,
                        buy_from: self.settlements(buy_from)?,
                        buy_at: self.settlements(buy_at)?,
                    },
                    RuleView::SupplyTown { towns } => components::StockRule::SupplyTown(self.settlements(towns)?),
                    RuleView::SellToTown { towns } => components::StockRule::SellToTown(self.settlements(towns)?),
                    RuleView::Export { towns } => components::StockRule::Export(self.settlements(towns)?),
                })
            })
            .collect()
    }

    fn settlements(&mut self, ids: &[String]) -> Option<Vec<Entity>> {
        let mut towns = Vec::new();
        for id in ids {
            let town = self.settlement(id)?;
            if !towns.contains(&town) {
                towns.push(town);
            }
        }
        Some(towns)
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

    pub fn town_trade(&mut self, settlement_id: &str, days: u32) -> Option<TownTradeView> {
        TownTradeView::of(&mut self.world, settlement_id, days)
    }

    pub fn resource_rules(&mut self, kingdom_id: &str, resource_id: &str, days: u32) -> Option<ResourceRulesView> {
        ResourceRulesView::of(&mut self.world, kingdom_id, resource_id, days)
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
