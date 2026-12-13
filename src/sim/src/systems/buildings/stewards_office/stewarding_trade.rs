use bevy_ecs::prelude::*;

use crate::systems::{Carters, KingdomStores, Trip, is_urgent};
use crate::components::*;

pub fn stewarding_trade(
    offices: Query<(Entity, &BuildingSettlement), With<BuildingTreasury>>,
    capitals: Query<&SettlementCapitalOf>,
    mut stores: KingdomStores,
    mut carters: Carters,
) {
    for (office, located) in &offices {
        // The steward's office stands in a capital: find the kingdom's towns.
        let Ok(capital_of) = capitals.get(located.0) else { continue };
        let towns = stores.towns(capital_of.get());

        // What each town demands, what runs out first at the top.
        let mut wants: Vec<(usize, Entity, u32, f32)> = (0..towns.len())
            .flat_map(|to| stores.demands(&towns[to]).into_iter().map(move |(r, n)| (to, r, n)))
            .map(|(to, r, n)| (to, r, n, stores.days_left(&towns[to], r)))
            .collect();
        wants.sort_by(|a, b| a.3.total_cmp(&b.3));

        for (to, resource, mut want, days_left) in wants {
            // Who can spare it, the nearest first.
            let mut suppliers: Vec<(usize, u32)> = (0..towns.len())
                .filter(|&from| stores.surplus(&towns[from], resource) > 0)
                .filter_map(|from| Some((from, carters.days(towns[from].settlement, towns[to].settlement)?)))
                .collect();
            suppliers.sort_by_key(|&(_, days)| days);

            // Their carts deliver it, as many as they can spare; for what they can't take, the town sends
            // its own to fetch it, which takes twice as long.
            for (from, days) in suppliers {
                for errand in [ConvoyErrand::Deliver, ConvoyErrand::Fetch] {
                    let (home, away, arrives) = match errand {
                        ConvoyErrand::Fetch => (&towns[to], &towns[from], days * 2),
                        _ => (&towns[from], &towns[to], days),
                    };
                    let amount = want.min(stores.surplus(&towns[from], resource)).min(stores.room(&towns[to]));
                    let amount = carters.crew(office, home, false).takes(amount, is_urgent(days_left, arrives));
                    want -= carters.send(&mut stores, Trip { office, home, to: away, errand, resource, amount, origin: Origin::Kingdom });
                }
            }
        }
    }
}
