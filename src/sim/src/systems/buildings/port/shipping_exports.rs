use std::collections::BTreeMap;

use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::Coinage;
use crate::systems::{KingdomStores, KingdomTreasuries};

pub fn shipping_exports(
    coinage: Res<Coinage>,
    mut agreements: Query<(
        &AgreementFrom,
        &AgreementTo,
        &AgreementGood,
        &AgreementRate,
        &AgreementExport,
        &mut AgreementOwed,
        &mut AgreementDeliveries,
        &mut AgreementShortfall,
        Option<&mut AgreementOnce>,
    )>,
    mut ports: Query<(Entity, &BuildingOfKind, &mut BuildingLogistics, &mut BuildingPortHold)>,
    kinds: Query<&BuildingKindPort>,
    prices: Query<&ResourcePrice>,
    mut stores: KingdomStores,
    mut treasuries: KingdomTreasuries,
    mut log: MessageWriter<ActionMessage>,
) {
    // The port's own town needs no wagons: its exports go from its storehouses to the quay each day, as far as it can
    // spare them and the hold has room; a one-time shipment, as much of what is left as it can.
    let mut exported: BTreeMap<(Entity, Entity), BTreeMap<Entity, u32>> = BTreeMap::new();
    for (from, to, good, rate, export, mut owed, mut deliveries, mut shortfall, mut once) in &mut agreements {
        if from.0 != to.0 {
            continue;
        }
        let Ok((.., logistics, mut hold)) = ports.get_mut(export.0) else { continue };
        let Some(town) = stores.town(from.0) else { continue };
        let room = logistics.capacity.saturating_mul(BuildingPortHold::DAYS).saturating_sub(hold.total());
        let spare = stores.spare(&town, good.0);
        let wanted = if once.is_some() { owed.0 } else { rate.0 };
        let took = stores.withdraw(&town, good.0, wanted.min(room).min(spare));
        if let Some(once) = once.as_deref_mut() {
            owed.0 -= took;
            once.delivered += took;
        }
        if took > 0 {
            *hold.0.entry((from.0, good.0)).or_default() += took;
            *exported.entry((town.keeper, to.0)).or_default().entry(good.0).or_default() += took;
        }
        deliveries.push(took);
        *shortfall = match took {
            t if t >= wanted => AgreementShortfall::None,
            _ if room < spare => AgreementShortfall::PortFull,
            _ => AgreementShortfall::SourceShort,
        };
    }

    // Merchants buy what the port holds, as much as it can ship today, a like share of each lot. Each lot is paid
    // for at the port's share of its price, to the treasury of the kingdom that exported it.
    for (port, of_kind, mut logistics, mut hold) in &mut ports {
        let total = hold.total();
        if total == 0 {
            continue;
        }
        let buys_at = kinds.get(of_kind.0).map_or(0.0, |k| k.buys_at) as f64;
        let share = (logistics.left() as f64 / total as f64).min(1.0);
        let mut left = logistics.left();
        let mut sold: BTreeMap<Entity, u32> = BTreeMap::new();
        let mut earned = 0;
        for (&(from, good), amount) in hold.0.iter_mut() {
            let n = ((*amount as f64 * share).ceil() as u32).min(*amount).min(left);
            if n == 0 {
                continue;
            }
            *amount -= n;
            left -= n;
            *sold.entry(good).or_default() += n;
            let money = (prices.get(good).map_or(0, |p| p.0) as f64 * n as f64 * buys_at).floor() as u64;
            if let Some(mut treasury) = treasuries.of(from) {
                coinage.put(&mut treasury.0, coinage.coins(money));
                earned += money;
            }
        }
        hold.0.retain(|_, n| *n > 0);
        logistics.used += sold.values().sum::<u32>();
        if let Some(message) = ActionMessage::of(port, sold, |goods| Action::Shipped { goods, money: earned }) {
            log.write(message);
        }
    }

    // Log what the port's own town took to the quay.
    for ((keeper, to), goods) in exported {
        if let Some(message) = ActionMessage::of(keeper, goods, |goods| Action::Exported { goods, to }) {
            log.write(message);
        }
    }
}
