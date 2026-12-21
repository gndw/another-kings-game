use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{ResourceRefView, StockKeepView, TownRefView};
use crate::components::*;
use crate::resources::Routes;
use crate::view::stockview::{town_buildings, town_need};

const MADE_DAYS: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgreementKindView {
    Town,
    PortSale,
    PortPurchase,
}

impl AgreementKindView {
    pub fn kind(self) -> AgreementKind {
        match self {
            AgreementKindView::Town => AgreementKind::Town,
            AgreementKindView::PortSale => AgreementKind::PortSale,
            AgreementKindView::PortPurchase => AgreementKind::PortPurchase,
        }
    }

    pub fn of(kind: AgreementKind) -> Self {
        match kind {
            AgreementKind::Town => AgreementKindView::Town,
            AgreementKind::PortSale => AgreementKindView::PortSale,
            AgreementKind::PortPurchase => AgreementKindView::PortPurchase,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AgreementModeView {
    Auto { refill: u32, hold: u32 },
    Fixed { daily: u32 },
}

impl AgreementModeView {
    pub fn mode(self) -> Option<AgreementMode> {
        match self {
            AgreementModeView::Auto { refill, hold } if REFILL_SPEEDS.contains(&refill) && HOLD_LEVELS.contains(&hold) => Some(AgreementMode::Auto { refill, hold }),
            AgreementModeView::Fixed { daily } if daily > 0 => Some(AgreementMode::Fixed(daily)),
            _ => None,
        }
    }

    pub fn of(mode: AgreementMode) -> Self {
        match mode {
            AgreementMode::Auto { refill, hold } => AgreementModeView::Auto { refill, hold },
            AgreementMode::Fixed(daily) => AgreementModeView::Fixed { daily },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AgreementStateView {
    Idle,
    Refilling { days: u32 },
    Holding,
    Above,
    Covered,
    Selling,
}

impl AgreementStateView {
    fn of(state: AgreementState) -> Self {
        match state {
            AgreementState::Idle => AgreementStateView::Idle,
            AgreementState::Refilling { days } => AgreementStateView::Refilling { days },
            AgreementState::Holding => AgreementStateView::Holding,
            AgreementState::Above => AgreementStateView::Above,
            AgreementState::Covered => AgreementStateView::Covered,
            AgreementState::Selling => AgreementStateView::Selling,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartsView {
    pub from: u32,
    pub to: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgreementPlanView {
    pub resource: String,
    pub kind: AgreementKindView,
    pub from: String,
    pub to: String,
    pub into_block: Option<u32>,
    pub from_block: Option<u32>,
    pub mode: AgreementModeView,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YardView {
    pub town: TownRefView,
    pub has_yard: bool,
    pub carts: u32,
    pub carters: u32,
    pub carters_needed: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DealView {
    pub mode: AgreementModeView,
    pub state: AgreementStateView,
    pub wanted: u32,
    pub need: u32,
    pub carts: CartsView,
    pub carries: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgreementView {
    pub resource: ResourceRefView,
    pub kind: AgreementKindView,
    pub from: TownRefView,
    pub to: TownRefView,
    pub exists: bool,
    pub road_days: Option<u32>,
    pub capacity: u32,
    pub mode: AgreementModeView,
    pub deal: Option<DealView>,
    pub refill_speeds: Vec<u32>,
    pub hold_levels: Vec<u32>,
    pub taper_days: u32,
    pub need_a_day: u32,
    pub held: u32,
    pub targets: Vec<u32>,
    pub spare: u32,
    pub into_blocks: Vec<StockKeepView>,
    pub into_block: Option<u32>,
    pub from_blocks: Vec<StockKeepView>,
    pub from_block: Option<u32>,
    pub yards: Vec<YardView>,
}

pub(crate) fn wagon_yard(world: &World, town: Entity) -> Option<(Entity, u32)> {
    town_buildings(world, town).find_map(|b| {
        let kind = world.get::<BuildingOfKind>(b)?.0;
        world.get::<BuildingKindWagons>(kind).map(|w| (b, w.capacity))
    })
}

pub(crate) fn road_days(world: &World, route: &AgreementRoute) -> Option<u32> {
    world.get_resource::<Routes>().and_then(|r| r.days(route.from, route.to))
}

fn capacity(world: &World, route: &AgreementRoute) -> u32 {
    let (first, second) = match route.kind {
        AgreementKind::PortPurchase => (route.to, route.from),
        _ => (route.from, route.to),
    };
    wagon_yard(world, first).or_else(|| wagon_yard(world, second)).map_or(0, |(_, c)| c)
}

fn yard_share(world: &World, yard: Entity) -> f32 {
    let on = world.get::<BuildingEnabled>(yard).is_none_or(|e| e.0);
    if on { world.get::<BuildingStaff>(yard).map_or(0.0, |s| s.share()) } else { 0.0 }
}

pub(crate) fn find_agreement(world: &mut World, route: &AgreementRoute, resource: Entity) -> Option<Entity> {
    let mut all = world.query::<(Entity, &AgreementRoute, &AgreementResource)>();
    all.iter(world).find(|(_, r, res)| *r == route && res.0 == resource).map(|(e, ..)| e)
}

fn carries(world: &World, route: &AgreementRoute, carts: &AgreementCarts) -> u32 {
    let staffed: f32 = [route.from, route.to].into_iter().filter_map(|t| wagon_yard(world, t).map(|(y, _)| carts.of(route, t) as f32 * yard_share(world, y))).sum();
    agreement_throughput(staffed, capacity(world, route), road_days(world, route).unwrap_or(1))
}

fn made(world: &World, town: Entity, resource: Entity) -> u32 {
    let (mut made, mut counted) = (0u64, 0usize);
    for b in town_buildings(world, town) {
        let Some(history) = world.get::<BuildingHistory>(b) else { continue };
        let last = history.last(MADE_DAYS);
        counted = counted.max(last.clone().count());
        made += last.map(|d| d.produced.get(&resource).copied().unwrap_or(0) as u64).sum::<u64>();
    }
    if counted == 0 { 0 } else { (made / counted as u64) as u32 }
}

impl DealView {
    pub(crate) fn of(world: &World, agreement: Entity) -> Option<Self> {
        let route = world.get::<AgreementRoute>(agreement)?;
        let carts = world.get::<AgreementCarts>(agreement)?;
        let aim = world.get::<AgreementAim>(agreement).copied().unwrap_or_default();
        Some(DealView {
            mode: AgreementModeView::of(*world.get::<AgreementMode>(agreement)?),
            state: AgreementStateView::of(aim.state),
            wanted: aim.wanted,
            need: aim.need,
            carts: CartsView { from: carts.from, to: carts.to },
            carries: carries(world, route, carts),
        })
    }
}

fn keeps(plan: Option<&StockPlan>) -> Vec<StockKeepView> {
    plan.map_or(Vec::new(), |p| {
        p.blocks
            .iter()
            .map(|b| match b.keep {
                StockKeep::Days(days) => StockKeepView::Days { days },
                StockKeep::Amount(amount) => StockKeepView::Amount { amount },
            })
            .collect()
    })
}

impl AgreementView {
    pub fn of(world: &mut World, route: AgreementRoute, resource: Entity) -> Option<Self> {
        let existing = find_agreement(world, &route, resource);
        let world = &*world;
        let mode = existing.and_then(|a| world.get::<AgreementMode>(a)).copied().unwrap_or_default();
        let plan_of = |t: Entity| world.get::<SettlementStock>(t).and_then(|s| s.0.get(&resource));
        let outcome_of = |t: Entity| world.get::<SettlementStockOutcomes>(t).and_then(|o| o.0.get(&resource)).cloned().unwrap_or_default();
        let (taker, giver) = match route.kind {
            AgreementKind::Town => (Some(route.to), Some(route.from)),
            AgreementKind::PortPurchase => (Some(route.to), None),
            AgreementKind::PortSale => (None, Some(route.from)),
        };
        let into_link = match route.kind {
            AgreementKind::Town => TradeLink::Town(route.from),
            _ => TradeLink::Port(route.from),
        };
        let from_link = match route.kind {
            AgreementKind::Town => TradeLink::Town(route.to),
            _ => TradeLink::Port(route.to),
        };
        let into_block = taker.and_then(plan_of).and_then(|p| p.blocks.iter().position(|b| b.imports.contains(&into_link))).map(|i| i as u32);
        let from_block = giver.and_then(plan_of).and_then(|p| p.blocks.iter().position(|b| b.exports.contains(&from_link))).map(|i| i as u32);
        let carts = existing.and_then(|a| world.get::<AgreementCarts>(a)).copied().unwrap_or_default();
        let yards = [route.from, route.to]
            .into_iter()
            .filter(|&t| route.carted_from(t))
            .filter_map(|t| {
                let yard = wagon_yard(world, t);
                let staff = yard.and_then(|(y, _)| world.get::<BuildingStaff>(y)).copied().unwrap_or_default();
                Some(YardView { town: TownRefView::of(world, t)?, has_yard: yard.is_some(), carts: carts.of(&route, t), carters: staff.assigned, carters_needed: staff.needed })
            })
            .collect();
        let (need_a_day, held, targets) = match taker {
            Some(t) => {
                let o = outcome_of(t);
                let held = o.blocks.iter().map(|b| b.fill).sum::<u32>() + o.shared;
                let targets = o.blocks.iter().scan(0, |sum, b| {
                    *sum += b.size;
                    Some(*sum)
                });
                (town_need(world, t, resource).saturating_sub(made(world, t, resource)), held, targets.collect())
            }
            None => {
                let t = route.from;
                (made(world, t, resource).saturating_sub(town_need(world, t, resource)), 0, Vec::new())
            }
        };
        let spare = giver.map_or(0, |g| {
            let o = outcome_of(g);
            match from_block {
                Some(i) => o.blocks.get(i as usize).map_or(0, |b| b.fill),
                None => o.shared,
            }
        });
        Some(AgreementView {
            resource: ResourceRefView::of(world, resource)?,
            kind: AgreementKindView::of(route.kind),
            from: TownRefView::of(world, route.from)?,
            to: TownRefView::of(world, route.to)?,
            exists: existing.is_some(),
            road_days: road_days(world, &route),
            capacity: capacity(world, &route),
            mode: AgreementModeView::of(mode),
            deal: existing.and_then(|a| DealView::of(world, a)),
            refill_speeds: REFILL_SPEEDS.to_vec(),
            hold_levels: HOLD_LEVELS.to_vec(),
            taper_days: TAPER_DAYS,
            need_a_day,
            held,
            targets,
            spare,
            into_blocks: keeps(taker.and_then(plan_of)),
            into_block,
            from_blocks: keeps(giver.and_then(plan_of)),
            from_block,
            yards,
        })
    }
}
