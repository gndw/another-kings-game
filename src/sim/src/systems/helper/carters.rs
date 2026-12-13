//! Not a system: how the trading systems send carts to other towns. `Carters` knows how many a town can spare
//! today, and puts them on the road as a convoy.

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::systems::{KingdomStores, Town};
use crate::components::*;
use crate::messages::{Action, ActionMessage};
use crate::resources::{ConvoysSent, Routes};

/// With fewer days of something left than this once a delivery arrives, carts go for it half empty.
const CLOSE_CALL_DAYS: f32 = 5.0;

/// Whether what lasts `days_left` days runs out, or nearly, before a delivery that takes `days`.
pub fn is_urgent(days_left: f32, days: u32) -> bool {
    days_left < days as f32 + CLOSE_CALL_DAYS
}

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

/// What a convoy is sent to do: `home`'s carts go to the town `to`, for the steward in `office`.
pub struct Trip<'a> {
    pub office: Entity,
    pub home: &'a Town,
    pub to: &'a Town,
    pub errand: ConvoyErrand,
    pub resource: Entity,
    pub amount: u32,
    pub origin: Origin,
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
        (&'static BuildingOfKind, &'static BuildingStaff, &'static BuildingEfficiency, &'static mut BuildingLogistics, &'static mut BuildingCartsAway),
        Without<BuildingTreasury>,
    >,
    offices: Query<'w, 's, &'static mut BuildingLogistics, With<BuildingTreasury>>,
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

    /// The carts `town` can spare today, as far as the steward in `office` can still direct more. Some always
    /// stay in town, and goods to `export` get only part of the rest.
    pub fn crew(&self, office: Entity, town: &Town, export: bool) -> Crew {
        let Some((of_kind, staff, efficiency, logistics, away)) = self.yard(town.settlement).and_then(|y| self.yards.get(y).ok()) else {
            return Crew::default();
        };
        let Ok(kind) = self.kinds.get(of_kind.0) else { return Crew::default() };

        // Only its own carters leave town: those hired for a while stay.
        let may_leave = staff.assigned as f32 * (1.0 - kind.home_share);
        let mut carts = (may_leave as u32).saturating_sub(away.total);
        if export {
            carts = carts.min(((may_leave * kind.export_share) as u32).saturating_sub(away.exporting));
        }

        // And only those that haven't worked in town today.
        let a_day = scale(kind.load * kind.trips_per_day, efficiency.0);
        let idle = logistics.left() / a_day.max(1);
        let directed = self.offices.get(office).map_or(0, |o| o.left());
        Crew { carts: carts.min(idle).min(directed), load: scale(kind.load, efficiency.0) }
    }

    /// Put carts on the road, with the goods taken from the storehouses they come from. Returns how much they
    /// took: nothing if no carts are free or no roads go there.
    pub fn send(&mut self, stores: &mut KingdomStores, trip: Trip) -> u32 {
        let Trip { office, home, to, errand, resource, amount, origin } = trip;
        let crew = self.crew(office, home, errand == ConvoyErrand::Export);
        let (Some(yard), Some(days)) = (self.yard(home.settlement), self.days(home.settlement, to.settlement)) else { return 0 };
        let amount = amount.min(crew.carts * crew.load);
        if amount == 0 {
            return 0;
        }

        // Set the goods aside, and expect them where they go.
        let (giver, taker) = if errand == ConvoyErrand::Fetch { (to, home) } else { (home, to) };
        let amount = stores.take(giver, resource, amount);
        if errand != ConvoyErrand::Export {
            stores.expect(taker, resource, amount);
        }

        // The carts leave town, and the steward has that many more to look after.
        let carts = amount.div_ceil(crew.load);
        if let Ok((of_kind, _, efficiency, mut logistics, mut away)) = self.yards.get_mut(yard) {
            let a_day = self.kinds.get(of_kind.0).map_or(0, |k| scale(k.load * k.trips_per_day, efficiency.0));
            logistics.capacity = logistics.capacity.saturating_sub(a_day * carts);
            away.total += carts;
            if errand == ConvoyErrand::Export {
                away.exporting += carts;
            }
        }
        if let Ok(mut directed) = self.offices.get_mut(office) {
            directed.used += carts;
        }
        self.sent.0 += 1;
        self.commands.spawn((
            ConvoyId(self.sent.0),
            ConvoyYard(yard),
            ConvoyCarts(carts),
            errand,
            ConvoyRoute { home: home.settlement, to: to.settlement, days },
            ConvoyDay(0),
            ConvoyCargo { resource, amount, origin },
        ));

        // Goods to fetch are logged once the carts are there (`driving_convoys`).
        if errand != ConvoyErrand::Fetch {
            self.log.write_batch(ActionMessage::of(home.keeper, [(resource, amount)], |goods| Action::Shipped { to: to.settlement, goods }));
        }
        amount
    }
}
