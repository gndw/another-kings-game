use bevy_ecs::prelude::*;

use crate::systems::KingdomStores;
use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn driving_convoys(
    mut commands: Commands,
    mut convoys: Query<(Entity, &ConvoyYard, &ConvoyCarts, &ConvoyErrand, &ConvoyRoute, &mut ConvoyDay, &mut ConvoyCargo)>,
    mut yards: Query<&mut BuildingCartsAway>,
    mut stores: KingdomStores,
    mut log: MessageWriter<ActionMessage>,
) {
    for (convoy, yard, carts, errand, route, mut day, mut cargo) in &mut convoys {
        // A day further along the road, unless it still waits to unload.
        let unloads_on = errand.unloads_on(route);
        if day.0 != unloads_on || cargo.amount == 0 {
            day.0 += 1;
        }

        // Carts sent to fetch goods load them where they were set aside.
        if *errand == ConvoyErrand::Fetch && day.0 == route.days {
            if let Some(giver) = stores.town(route.to) {
                let goods = [(cargo.resource, cargo.amount)];
                log.write_batch(ActionMessage::of(giver.keeper, goods, |goods| Action::Shipped { to: route.home, goods }));
            }
        }

        // Unload into the storehouses, which take it even if they are full. What is for overseas is sold off the
        // carts at the port instead, as far as it has cargo room; the rest waits on them (`trading_port`).
        if *errand != ConvoyErrand::Export && day.0 == unloads_on && cargo.amount > 0 {
            if let Some(taker) = stores.town(errand.goods_to(route)) {
                let from = if *errand == ConvoyErrand::Fetch { route.to } else { route.home };
                let goods = [(cargo.resource, std::mem::take(&mut cargo.amount))];
                stores.put(&taker, cargo.resource, goods[0].1, cargo.origin);
                log.write_batch(ActionMessage::of(taker.keeper, goods, |goods| Action::Received { from, goods }));
            }
        }

        // Home again and empty: the carts can leave again from tomorrow.
        if day.0 >= route.days * 2 && cargo.amount == 0 {
            if let Ok(mut away) = yards.get_mut(yard.0) {
                away.total -= carts.0;
                if *errand == ConvoyErrand::Export {
                    away.exporting -= carts.0;
                }
            }
            commands.entity(convoy).despawn();
        }
    }
}
