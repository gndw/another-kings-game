use bevy_ecs::prelude::*;

use crate::components::*;

/// The monthly work of every settlement, in the [`OnMonth`](super::OnMonth) schedule (the first
/// day of each month):
///
/// 1. Feed: each building, in the order the settlement lists them, takes what it consumes from
///    the stockpile. If all of it is there it is `Active`; if not it takes nothing and is
///    `Inactive` for the month.
/// 2. Produce: each active building puts its output into the stockpile, until the stockpile is
///    full (its storage buildings' capacity, all resources together). What doesn't fit is lost.
///
/// Feeding comes first, so this month's harvest feeds next month's workers.
pub fn producing_resources(
    mut settlements: Query<(&SettlementBuildings, &mut SettlementStockpile)>,
    mut buildings: Query<(&BuildingOfKind, &BuildingLevel, &mut BuildingStatus)>,
    kinds: Query<(
        &BuildingKindUpgrades,
        Option<&BuildingKindProduces>,
        Option<&BuildingKindConsumes>,
        Option<&BuildingKindCapacity>,
    )>,
) {
    for (settlement_buildings, mut stockpile) in &mut settlements {
        let mut capacity = 0;
        let mut active = Vec::new();

        for building in settlement_buildings.iter() {
            let Ok((of_kind, level, mut status)) = buildings.get_mut(building) else { continue };
            let Ok((upgrades, produces, consumes, storage)) = kinds.get(of_kind.0) else { continue };
            let Some(m) = upgrades.multipliers(level.0) else { continue };
            if let Some(c) = storage {
                capacity += scale(c.0, m.capacity);
            }

            let needs: Vec<_> = consumes
                .map(|c| c.0.iter().map(|a| (a.resource, scale(a.amount, m.consumes))).collect())
                .unwrap_or_default();
            let fed = needs.iter().all(|&(r, n)| stockpile.0.get(&r).copied().unwrap_or(0) >= n);
            if fed {
                for &(r, n) in &needs {
                    *stockpile.0.entry(r).or_default() -= n;
                }
                if let Some(p) = produces {
                    active.push((&p.0, m.output));
                }
            }
            *status = if fed { BuildingStatus::Active } else { BuildingStatus::Inactive };
        }

        for (produces, multiplier) in active {
            for a in produces {
                let free = capacity.saturating_sub(stockpile.total());
                let added = scale(a.amount, multiplier).min(free);
                if added > 0 {
                    *stockpile.0.entry(a.resource).or_default() += added;
                }
            }
        }
        stockpile.0.retain(|_, n| *n > 0);
    }
}
