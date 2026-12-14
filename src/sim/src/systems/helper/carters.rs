//! Not a system: how carts are sent to other towns. `Carters` knows how many a town can spare today, and puts
//! them on the road as a convoy. Nothing sends any for now: trade is being worked out anew.

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::systems::{KingdomStores, Town};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{ConvoysSent, Routes};

/// The carts a town can send out today.
#[derive(Debug, Clone, Copy, Default)]
pub struct Crew {
    pub carts: u32,
    /// How many goods each takes.
    pub load: u32,
}

impl Crew {
    /// How much of `amount` they take: only full loads, unless it is `urgent`.
    pub fn takes(&self, amount: u32, urgent: bool) -> u32 {
        if self.carts == 0 || self.load == 0 {
            return 0;
        }
        match amount / self.load {
            0 if urgent => amount,
            full => full.min(self.carts) * self.load,
        }
    }
}

/// What a convoy is sent to do: `home`'s carts go to the town `to`.
pub struct Trip<'a> {
    pub home: &'a Town,
    pub to: &'a Town,
    pub errand: ConvoyErrand,
    pub resource: Entity,
    pub amount: u32,
}

#[derive(SystemParam)]
pub struct Carters<'w, 's> {
    commands: Commands<'w, 's>,
    routes: Res<'w, Routes>,
    sent: ResMut<'w, ConvoysSent>,
    settlements: Query<'w, 's, &'static SettlementBuildings>,
    kinds: Query<'w, 's, &'static BuildingKindCarts>,
    yards: Query<
        'w,
        's,
        (&'static BuildingOfKind, &'static BuildingEfficiency, &'static mut BuildingLogistics, &'static mut BuildingCartsAway),
    >,
    pub log: MessageWriter<'w, ActionMessage>,
}

impl Carters<'_, '_> {
    /// How many days it is from one settlement to another; `None` if no roads join them.
    pub fn days(&self, from: Entity, to: Entity) -> Option<u32> {
        self.routes.between(from, to).map(|r| r.days)
    }

    fn yard(&self, settlement: Entity) -> Option<Entity> {
        self.settlements.get(settlement).ok()?.iter().find(|&b| self.yards.contains(b))
    }

    /// The carts `town` can spare today: those at home.
    pub fn crew(&self, town: &Town) -> Crew {
        let Some((of_kind, efficiency, logistics, _)) = self.yard(town.settlement).and_then(|y| self.yards.get(y).ok()) else {
            return Crew::default();
        };
        let load = self.kinds.get(of_kind.0).map_or(0, |k| scale(k.load, efficiency.0));
        Crew { carts: logistics.left(), load }
    }

    /// Put carts on the road, with the goods taken from the storehouses they come from. Returns how much they
    /// took: nothing if no carts are free or no roads go there.
    pub fn send(&mut self, stores: &mut KingdomStores, trip: Trip) -> u32 {
        let Trip { home, to, errand, resource, amount } = trip;
        let crew = self.crew(home);
        let (Some(yard), Some(days)) = (self.yard(home.settlement), self.days(home.settlement, to.settlement)) else { return 0 };
        let amount = amount.min(crew.carts * crew.load);
        if amount == 0 {
            return 0;
        }

        // Set the goods aside, and expect them where they go.
        let (giver, taker) = if errand == ConvoyErrand::Fetch { (to, home) } else { (home, to) };
        let amount = stores.withdraw(giver, resource, amount);
        stores.expect(taker, resource, amount);

        // The carts leave town.
        let carts = amount.div_ceil(crew.load);
        if let Ok((_, _, mut logistics, mut away)) = self.yards.get_mut(yard) {
            logistics.used += carts;
            away.0 += carts;
        }
        self.sent.0 += 1;
        self.commands.spawn((
            ConvoyId(self.sent.0),
            ConvoyYard(yard),
            ConvoyCarts(carts),
            errand,
            ConvoyRoute { home: home.settlement, to: to.settlement, days },
            ConvoyDay(0),
            ConvoyCargo { resource, amount },
        ));

        // Goods to fetch are logged once the carts are there (`driving_convoys`).
        if errand != ConvoyErrand::Fetch {
            self.log.write_batch(ActionMessage::of(home.keeper, [(resource, amount)], |goods| Action::Shipped { to: to.settlement, goods }));
        }
        amount
    }
}
