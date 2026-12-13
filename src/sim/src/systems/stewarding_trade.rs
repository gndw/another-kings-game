use bevy_ecs::prelude::*;

use super::KingdomStores;
use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn stewarding_trade(
    mut stewards: Query<(&mut BuildingLogistics, &BuildingSettlement), With<BuildingTreasury>>,
    capitals: Query<&SettlementCapitalOf>,
    mut stores: KingdomStores,
    mut log: MessageWriter<ActionMessage>,
) {
    for (mut logistics, located) in &mut stewards {
        // The steward's office stands in a capital: find the kingdom's towns.
        let Ok(capital_of) = capitals.get(located.0) else { continue };
        let towns = stores.towns(capital_of.get());

        // Go through the towns in order, and fill what each one demands.
        for to in 0..towns.len() {
            for (resource, want) in stores.demands(&towns[to]) {
                // Who can spare it, the most first.
                let mut suppliers: Vec<(usize, u32)> = (0..towns.len())
                    .filter(|&from| from != to)
                    .map(|from| (from, stores.surplus(&towns[from], resource)))
                    .filter(|&(_, n)| n > 0)
                    .collect();
                suppliers.sort_by(|a, b| b.1.cmp(&a.1));

                // Ship from one supplier after another until the demand is filled, there is no
                // room, or the office can move no more today. Goods arrive the same day.
                let mut left = want;
                for (from, spare) in suppliers {
                    let amount = left.min(spare).min(stores.room(&towns[to])).min(logistics.left());
                    if amount == 0 {
                        break;
                    }
                    let sent = stores.take(&towns[from], resource, amount);
                    stores.put(&towns[to], resource, sent, Origin::Kingdom);
                    left -= sent;
                    logistics.used += sent;

                    // Log the shipment on both towns.
                    let goods = [(resource, sent)];
                    log.write_batch(ActionMessage::of(towns[from].administration, goods, |goods| Action::Shipped {
                        to: towns[to].settlement,
                        goods,
                    }));
                    log.write_batch(ActionMessage::of(towns[to].administration, goods, |goods| Action::Received {
                        from: towns[from].settlement,
                        goods,
                    }));
                }
            }
        }
    }
}
