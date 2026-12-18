use std::collections::{BTreeMap, BTreeSet};

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{Coinage, Routes};
use crate::systems::{KingdomStores, KingdomTreasuries, Town};

type Agreements<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static AgreementFrom,
        &'static AgreementTo,
        &'static AgreementGood,
        &'static AgreementRate,
        &'static mut AgreementOwed,
        &'static mut AgreementDeliveries,
        &'static mut AgreementShortfall,
    ),
>;

type Exports = BTreeMap<(Entity, Entity), BTreeMap<Entity, u32>>;

type Imports = BTreeMap<(Entity, Entity), (BTreeMap<Entity, u32>, u64)>;

pub fn carting_goods(
    routes: Res<Routes>,
    coinage: Res<Coinage>,
    mut agreements: Agreements,
    mut wagons: Query<(&WagonYard, &WagonHome, &WagonCapacity, &mut WagonCargo, &mut WagonTrip, &mut WagonLegs)>,
    yards: Query<(&BuildingStaff, &BuildingEnabled)>,
    kingdoms: Query<&SettlementKingdom>,
    prices: Query<&ResourcePrice>,
    exports_to: Query<&AgreementExport>,
    mut onces: Query<&mut AgreementOnce>,
    mut ports: Query<(&BuildingLogistics, &mut BuildingPortHold)>,
    mut stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    let mut exports = Exports::new();
    let mut imports = Imports::new();
    let mut delivered: BTreeMap<Entity, u32> = BTreeMap::new();
    let mut unpaid: BTreeSet<Entity> = BTreeSet::new();

    let port_full = |ports: &Query<(&BuildingLogistics, &mut BuildingPortHold)>, agreement: Entity| {
        exports_to.get(agreement).is_ok_and(|e| ports.get(e.0).is_ok_and(|(logistics, hold)| hold.is_full(logistics.capacity)))
    };

    for (agreement, from, to, _, rate, mut owed, ..) in &mut agreements {
        if from.0 == to.0 || port_full(&ports, agreement) || onces.contains(agreement) {
            continue;
        }
        owed.0 = routes.days(from.0, to.0).map_or(0, |days| (owed.0 + rate.0).min(AgreementOwed::cap(rate.0, days)));
    }

    for (_, home, capacity, mut cargo, mut trip, mut legs) in &mut wagons {
        let arrived = match &mut *trip {
            WagonTrip::Home => continue,
            WagonTrip::Out { day, days, .. } | WagonTrip::Back { day, days, .. } => {
                *day += 1;
                *day >= *days
            }
        };
        if !arrived {
            continue;
        }
        let mut deliver = |town: Entity, cargo: &mut WagonCargo| {
            let Some(at) = stores.town(town) else { return };
            for load in std::mem::take(&mut cargo.0) {
                let hold = exports_to.get(load.agreement).ok().and_then(|e| ports.get_mut(e.0).ok());
                if let (true, Some((_, mut hold))) = (load.to == town, hold) {
                    *hold.0.entry((load.from, load.resource)).or_default() += load.amount;
                    *delivered.entry(load.agreement).or_default() += load.amount;
                } else if load.to == town {
                    let money = pay(&coinage, &kingdoms, &prices, &mut treasuries, &load);
                    if money.is_none() {
                        unpaid.insert(load.agreement);
                    }
                    stores.store(&at, load.resource, load.amount);
                    *delivered.entry(load.agreement).or_default() += load.amount;
                    let (goods, paid) = imports.entry((at.keeper, load.from)).or_default();
                    *goods.entry(load.resource).or_default() += load.amount;
                    *paid += money.unwrap_or(0);
                } else if town == home.0 {
                    stores.store(&at, load.resource, load.amount);
                } else {
                    cargo.0.push(load);
                }
            }
        };
        match std::mem::take(&mut *trip) {
            WagonTrip::Out { to, days, loaded, fetch, .. } => {
                deliver(to, &mut cargo);
                legs.push(WagonLeg { from: home.0, to, loaded });
                if let Some(there) = stores.town(to) {
                    load(&mut stores, &mut agreements, &mut exports, &there, home.0, &mut cargo, capacity.0, &fetch);
                }
                *trip = WagonTrip::Back { from: to, day: 0, days, loaded: cargo.total() };
            }
            WagonTrip::Back { from, loaded, .. } => {
                deliver(home.0, &mut cargo);
                legs.push(WagonLeg { from, to: home.0, loaded });
                *trip = WagonTrip::Home;
            }
            WagonTrip::Home => {}
        }
    }

    let mut free: BTreeMap<Entity, u32> = BTreeMap::new();
    let mut out: BTreeMap<Entity, u32> = BTreeMap::new();
    for (yard, _, _, _, trip, _) in &wagons {
        *free.entry(yard.0).or_default() += 1;
        *out.entry(yard.0).or_default() += !matches!(trip, WagonTrip::Home) as u32;
    }
    for (yard, wagons) in free.iter_mut() {
        let usable = yards.get(*yard).map_or(0, |(staff, on)| if on.0 { (*wagons as f32 * staff.share()).floor() as u32 } else { 0 });
        *wagons = usable.saturating_sub(out[yard]);
    }

    for (yard, home, capacity, mut cargo, mut trip, _) in &mut wagons {
        if !matches!(*trip, WagonTrip::Home) || free.get(&yard.0).is_none_or(|&n| n == 0) {
            continue;
        }
        let Some(town) = stores.town(home.0) else { continue };
        let Some((to, days)) = best_trip(&routes, &stores, &agreements, &onces, &town, capacity.0) else { continue };
        let Some(there) = stores.town(to) else { continue };
        let loaded = load(&mut stores, &mut agreements, &mut exports, &town, to, &mut cargo, capacity.0, &[]);
        let fetch = plan_fetch(&stores, &mut agreements, &there, home.0, capacity.0);
        *trip = WagonTrip::Out { to, day: 0, days, loaded, fetch };
        *free.get_mut(&yard.0).expect("checked above") -= 1;
    }

    for (&agreement, &came) in &delivered {
        if let Ok(mut once) = onces.get_mut(agreement) {
            once.delivered += came;
        }
    }

    for (agreement, from, to, good, rate, owed, mut deliveries, mut shortfall) in &mut agreements {
        if from.0 == to.0 {
            continue;
        }
        let came = delivered.get(&agreement).copied().unwrap_or(0);
        deliveries.push(came);
        *shortfall = match routes.days(from.0, to.0) {
            None => AgreementShortfall::NoRoad,
            Some(_) if port_full(&ports, agreement) => AgreementShortfall::PortFull,
            Some(_) if unpaid.contains(&agreement) => AgreementShortfall::Unpaid,
            Some(_) if *shortfall == AgreementShortfall::Unpaid && came == 0 => AgreementShortfall::Unpaid,
            Some(_) if onces.contains(agreement) => match owed.0 {
                0 => AgreementShortfall::None,
                n if stores.town(from.0).map_or(0, |t| stores.spare(&t, good.0)) < n => AgreementShortfall::SourceShort,
                _ => AgreementShortfall::NoWagons,
            },
            Some(days) if owed.0 > rate.0 * (2 * days + 1) => {
                let spare = stores.town(from.0).map_or(0, |t| stores.spare(&t, good.0));
                if spare < owed.0 { AgreementShortfall::SourceShort } else { AgreementShortfall::NoWagons }
            }
            Some(_) => AgreementShortfall::None,
        };
    }

    for ((keeper, to), goods) in exports {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Exported { goods, to }) {
            log.write(message);
        }
    }
    for ((keeper, from), (goods, money)) in imports {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Imported { goods, from, money }) {
            log.write(message);
        }
    }
}

fn best_trip(routes: &Routes, stores: &KingdomStores, agreements: &Agreements, onces: &Query<&mut AgreementOnce>, home: &Town, capacity: u32) -> Option<(Entity, u32)> {
    #[derive(Default)]
    struct Trip {
        there: u32,
        back: u32,
        owed: u32,
        rate: u32,
    }
    let mut trips: BTreeMap<Entity, Trip> = BTreeMap::new();
    for (agreement, from, to, good, rate, owed, ..) in agreements {
        let (other, leaving) = match (from.0 == home.settlement, to.0 == home.settlement) {
            (true, _) => (to.0, true),
            (_, true) => (from.0, false),
            _ => continue,
        };
        let trip = trips.entry(other).or_default();
        trip.owed += owed.0;
        if !onces.contains(agreement) {
            trip.rate += rate.0;
        }
        let source = if leaving { Some(home) } else { None };
        let spare = match source {
            Some(town) => stores.spare(town, good.0),
            None => stores.town(from.0).map_or(0, |t| stores.spare(&t, good.0)),
        };
        let can = owed.0.min(spare);
        if leaving { trip.there += can } else { trip.back += can }
    }

    trips
        .into_iter()
        .filter_map(|(other, t)| {
            let days = routes.days(home.settlement, other)?.max(1);
            let carried = t.there.min(capacity) + t.back.min(capacity);
            let worth = carried >= capacity || (carried > 0 && t.owed >= t.rate * 2 * days);
            worth.then_some((carried, other, days))
        })
        .max_by_key(|&(carried, ..)| carried)
        .map(|(_, other, days)| (other, days))
}

fn load(
    stores: &mut KingdomStores,
    agreements: &mut Agreements,
    exports: &mut Exports,
    town: &Town,
    to: Entity,
    cargo: &mut WagonCargo,
    capacity: u32,
    fetch: &[(Entity, u32)],
) -> u32 {
    let mut take = |stores: &mut KingdomStores, agreement: Entity, good: Entity, wanted: u32, cargo: &mut WagonCargo| -> u32 {
        let room = capacity.saturating_sub(cargo.total());
        let took = stores.withdraw(town, good, wanted.min(room).min(stores.spare(town, good)));
        if took > 0 {
            cargo.0.push(WagonLoad { agreement, from: town.settlement, to, resource: good, amount: took });
            *exports.entry((town.keeper, to)).or_default().entry(good).or_default() += took;
        }
        took
    };

    for &(agreement, amount) in fetch {
        let Ok((_, _, _, good, _, mut owed, ..)) = agreements.get_mut(agreement) else { continue };
        let took = take(stores, agreement, good.0, amount, cargo);
        owed.0 += amount - took;
    }

    let mut owing: Vec<(Entity, Entity, u32)> = agreements
        .iter()
        .filter(|(_, from, t, _, _, owed, ..)| from.0 == town.settlement && t.0 == to && owed.0 > 0)
        .map(|(a, _, _, good, _, owed, ..)| (a, good.0, owed.0))
        .collect();
    owing.sort_by_key(|&(.., owed)| std::cmp::Reverse(owed));
    for (agreement, good, wanted) in owing {
        let took = take(stores, agreement, good, wanted, cargo);
        if let Ok((.., mut owed, _, _)) = agreements.get_mut(agreement) {
            owed.0 -= took;
        }
    }
    cargo.total()
}

fn plan_fetch(stores: &KingdomStores, agreements: &mut Agreements, there: &Town, to: Entity, capacity: u32) -> Vec<(Entity, u32)> {
    let mut owing: Vec<(Entity, Entity, u32)> = agreements
        .iter()
        .filter(|(_, from, t, _, _, owed, ..)| from.0 == there.settlement && t.0 == to && owed.0 > 0)
        .map(|(a, _, _, good, _, owed, ..)| (a, good.0, owed.0))
        .collect();
    owing.sort_by_key(|&(.., owed)| std::cmp::Reverse(owed));

    let mut room = capacity;
    let mut spare: BTreeMap<Entity, u32> = BTreeMap::new();
    let mut fetch = Vec::new();
    for (agreement, good, owed) in owing {
        let left = spare.entry(good).or_insert_with(|| stores.spare(there, good));
        let amount = owed.min(room).min(*left);
        if amount == 0 {
            continue;
        }
        *left -= amount;
        room -= amount;
        if let Ok((.., mut o, _, _)) = agreements.get_mut(agreement) {
            o.0 -= amount;
        }
        fetch.push((agreement, amount));
    }
    fetch
}

fn pay(coinage: &Coinage, kingdoms: &Query<&SettlementKingdom>, prices: &Query<&ResourcePrice>, treasuries: &mut KingdomTreasuries, load: &WagonLoad) -> Option<u64> {
    let (Ok(buyer), Ok(seller)) = (kingdoms.get(load.to), kingdoms.get(load.from)) else { return Some(0) };
    if buyer.0 == seller.0 || treasuries.of(load.from).is_none() {
        return Some(0);
    }

    let sum = prices.get(load.resource).map_or(0, |p| p.0) * load.amount as u64;
    let coins = coinage.pay(&mut treasuries.of(load.to)?.0, sum)?;
    if let Some(mut treasury) = treasuries.of(load.from) {
        coinage.put(&mut treasury.0, coins);
    }
    Some(sum)
}
