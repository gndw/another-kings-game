//! What money a town takes in and pays out a day.

use bevy_ecs::prelude::*;
use serde::Serialize;

use super::MoneyView;
use crate::components::*;
use crate::resources::Coinage;

/// How many days of history the market's takings are averaged over: the land panel's week.
const BALANCE_DAYS: usize = 7;

/// A town's money a day, in the most valuable currency: what its buildings pay their workers and what its Market
/// takes from the households.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BalanceView {
    /// What its buildings owe their workers a day, at today's staff.
    pub wages: MoneyView,
    /// What its Market took a day over the last week (`BuildingHistory`); 0 before a day is played.
    pub market: MoneyView,
    /// What its steward's office holds, if it has one: the kingdom's treasury.
    pub treasury: Option<MoneyView>,
}

impl BalanceView {
    /// The settlement's balance; `None` where no kingdom rules, as nobody is paid there.
    pub fn of_settlement(world: &World, settlement: Entity) -> Option<Self> {
        world.get::<SettlementKingdom>(settlement)?;
        let buildings = || world.get::<SettlementBuildings>(settlement).into_iter().flat_map(|bs| bs.iter());

        // The wage of every worker, by its class, where it works.
        let mut wages = 0;
        for building in buildings() {
            let b = world.entity(building);
            let Some(kind) = b.get::<BuildingOfKind>().and_then(|k| world.get::<BuildingKindWorkers>(k.0)) else { continue };
            for worker in b.get::<BuildingHouseholds>().into_iter().flat_map(|w| w.iter()) {
                wages += world.get::<HouseholdClass>(worker).map_or(0, |c| kind.wage(c.0));
            }
        }

        // What the town's buildings earned, a day over the days played of the last week.
        let mut earned = 0;
        let mut days = 0;
        for history in buildings().filter_map(|b| world.get::<BuildingHistory>(b)) {
            days = days.max(history.last(BALANCE_DAYS).count());
            earned += history.last(BALANCE_DAYS).map(|d| d.earned).sum::<u64>();
        }
        let market = if days == 0 { 0.0 } else { earned as f64 / days as f64 };

        // The kingdom's coins, all counted in the most valuable one, where its steward's office is.
        let coinage = world.resource::<Coinage>();
        let treasury = buildings()
            .find_map(|b| world.get::<BuildingTreasury>(b))
            .and_then(|t| MoneyView::of_sum(world, coinage.worth(&t.0) as f64));

        Some(BalanceView { wages: MoneyView::of_sum(world, wages as f64)?, market: MoneyView::of_sum(world, market)?, treasury })
    }
}
