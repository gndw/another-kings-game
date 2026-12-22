pub mod components;
pub mod data;
pub mod messages;
pub mod resources;
pub mod systems;
pub mod view;

use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

pub use data::{DataDef, DataError, DataSources, StateFiles};
pub use resources::{ActionLog, Calendar, GameClock, GameDate};
pub use view::{MigrationView, AgreementKindView, AgreementPlanView, AgreementView, ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, SettlementRowView, LocalUseRefView, StockKeepView, StockPlanView, TownStockView, TradeLinkRefView, TradeView};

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
                systems::fitting_carts,
                systems::sowing_fields,
                systems::feeding_households,
                systems::settling_households,
                systems::migrating_households,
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
                systems::fitting_carts,
                systems::staffing_buildings,
                systems::assessing_demands,
                systems::allocating_goods,
            )
                .chain(),
        );
        on_start.run(&mut world);

        let mut tick = Schedule::default();
        tick.add_systems((systems::advancing_date, systems::recording_actions, systems::recording_history, systems::recording_trades, systems::recording_agreements, systems::recording_migration).chain());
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
        self.settle_agreements();
        self.rethink();
        true
    }

    pub fn agreement(&mut self, resource_id: &str, kind: AgreementKindView, from_id: &str, to_id: &str) -> Option<AgreementView> {
        let (resource, from, to) = (self.resource(resource_id)?, self.settlement(from_id)?, self.settlement(to_id)?);
        if from == to {
            return None;
        }
        AgreementView::of(&mut self.world, components::AgreementRoute { kind: kind.kind(), from, to }, resource)
    }

    pub fn set_agreement(&mut self, plan: &AgreementPlanView) -> bool {
        use components::{AgreementKind, TradeLink};
        let (Some(resource), Some(from), Some(to)) = (self.resource(&plan.resource), self.settlement(&plan.from), self.settlement(&plan.to)) else { return false };
        let kind = plan.kind.kind();
        if from == to {
            return false;
        }
        let Some(mode) = plan.mode.mode() else { return false };
        let into = plan.into_block.map(|i| i as usize);
        let from_place = plan.from_block.map(|i| i as usize);
        let placed = match kind {
            AgreementKind::Town => {
                self.edit_plan(to, resource, |p| place_link(p, TradeLink::Town(from), true, into))
                    && self.edit_plan(from, resource, |p| {
                        p.blocks.iter_mut().for_each(|b| b.imports.retain(|&l| l != TradeLink::Town(to)));
                        place_link(p, TradeLink::Town(to), false, from_place)
                    })
            }
            AgreementKind::PortPurchase => self.edit_plan(to, resource, |p| place_link(p, TradeLink::Port(from), true, into)),
            AgreementKind::PortSale => self.edit_plan(from, resource, |p| place_link(p, TradeLink::Port(to), false, from_place)),
        };
        if !placed {
            return false;
        }
        self.settle_agreements();
        let route = components::AgreementRoute { kind, from, to };
        let Some(agreement) = view::find_agreement(&mut self.world, &route, resource) else { return false };
        self.world.entity_mut(agreement).insert(mode);
        self.rethink();
        true
    }

    fn edit_plan(&mut self, town: Entity, resource: Entity, change: impl FnOnce(&mut components::StockPlan) -> bool) -> bool {
        let mut stock = self.world.get::<components::SettlementStock>(town).cloned().unwrap_or_default();
        let plan = stock.0.entry(resource).or_default();
        if !change(plan) {
            return false;
        }
        plan.untangle();
        self.world.entity_mut(town).insert(stock);
        true
    }

    fn settle_agreements(&mut self) {
        let mut towns = self.world.query::<(Entity, &components::SettlementStock)>();
        let stocks: Vec<(Entity, components::SettlementStock)> = towns.iter(&self.world).map(|(e, s)| (e, s.clone())).collect();
        let mut wanted: BTreeSet<(components::AgreementRoute, Entity)> = BTreeSet::new();
        for (town, stock) in &stocks {
            for (&resource, plan) in &stock.0 {
                let gives_to = |giver: Entity| {
                    stocks.iter().find(|(t, _)| *t == giver).and_then(|(_, s)| s.0.get(&resource)).is_some_and(|p| p.exports_from(*town).is_some())
                };
                for route in components::AgreementRoute::wanted(*town, plan, gives_to) {
                    wanted.insert((route, resource));
                }
            }
        }
        let mut existing = self.world.query::<(Entity, &components::AgreementRoute, &components::AgreementResource)>();
        let have: Vec<(Entity, components::AgreementRoute, Entity)> = existing.iter(&self.world).map(|(e, route, r)| (e, *route, r.0)).collect();
        for &(agreement, route, resource) in &have {
            if !wanted.contains(&(route, resource)) {
                self.world.despawn(agreement);
            }
        }
        for (route, resource) in wanted {
            if have.iter().any(|&(_, r, res)| r == route && res == resource) {
                continue;
            }
            self.world.spawn((
                route,
                components::AgreementResource(resource),
                components::AgreementMode::default(),
                components::AgreementCarts::default(),
                components::AgreementAim::default(),
                components::AgreementHistory::default(),
            ));
        }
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
        self.world.run_system_cached(systems::fitting_carts).expect("fitting carts needs only what every world has");
        self.world.run_system_cached(systems::staffing_buildings).expect("staffing buildings needs only what every world has");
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

    pub fn migration(&mut self, settlement_id: &str, days: u32) -> Option<MigrationView> {
        MigrationView::of_settlement(&mut self.world, settlement_id, days)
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

fn place_link(plan: &mut components::StockPlan, link: components::TradeLink, import: bool, block: Option<usize>) -> bool {
    if import {
        let Some(i) = block.filter(|&i| i < plan.blocks.len()) else { return false };
        if !plan.blocks[i].imports.contains(&link) {
            plan.blocks.iter_mut().for_each(|b| b.imports.retain(|&l| l != link));
            plan.blocks[i].imports.push(link);
        }
        return true;
    }
    let target = match block {
        Some(i) if i < plan.blocks.len() => &plan.blocks[i].exports,
        Some(_) => return false,
        None => &plan.shared,
    };
    if !target.contains(&link) {
        plan.blocks.iter_mut().for_each(|b| b.exports.retain(|&l| l != link));
        plan.shared.retain(|&l| l != link);
        match block {
            Some(i) => plan.blocks[i].exports.push(link),
            None => plan.shared.push(link),
        }
    }
    true
}
