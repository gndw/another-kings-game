use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

#[derive(SystemParam)]
pub struct TownStock<'w, 's> {
    settlements: Query<'w, 's, (Option<&'static SettlementKingdom>, Option<&'static SettlementStock>, &'static SettlementBuildings)>,
    pacts: Query<'w, 's, &'static KingdomPacts>,
    halls: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingEnabled, &'static BuildingStaff)>,
    trading: Query<'w, 's, (), With<BuildingKindTradingHall>>,
    histories: Query<'w, 's, &'static BuildingHistory>,
}

impl TownStock<'_, '_> {
    pub fn plan(&self, settlement: Entity, resource: Entity) -> Option<&StockPlan> {
        self.settlements.get(settlement).ok()?.1?.0.get(&resource)
    }

    pub fn resources(&self, settlement: Entity) -> Vec<Entity> {
        self.settlements.get(settlement).ok().and_then(|(_, stock, _)| stock).map(|s| s.0.keys().copied().collect()).unwrap_or_default()
    }

    pub fn kingdom(&self, settlement: Entity) -> Option<Entity> {
        self.settlements.get(settlement).ok()?.0.map(|k| k.0)
    }

    pub fn partners(&self, a: Entity, b: Entity) -> bool {
        match (self.kingdom(a), self.kingdom(b)) {
            (Some(x), Some(y)) if x == y => true,
            (Some(x), Some(y)) => self.pacts.get(x).is_ok_and(|p| p.0.contains(&y)),
            _ => false,
        }
    }

    pub fn trades(&self, settlement: Entity) -> bool {
        let Ok((.., buildings)) = self.settlements.get(settlement) else { return false };
        buildings.iter().any(|b| {
            self.halls.get(b).is_ok_and(|(kind, on, staff)| self.trading.contains(kind.0) && on.0 && staff.share() > 0.0)
        })
    }

    pub fn made(&self, settlement: Entity, resource: Entity, days: usize) -> u32 {
        let Ok((.., buildings)) = self.settlements.get(settlement) else { return 0 };
        let (mut made, mut counted) = (0u64, 0usize);
        for b in buildings.iter() {
            let Ok(history) = self.histories.get(b) else { continue };
            let last = history.last(days);
            counted = counted.max(last.clone().count());
            made += last.map(|d| d.produced.get(&resource).copied().unwrap_or(0) as u64).sum::<u64>();
        }
        if counted == 0 { 0 } else { (made / counted as u64) as u32 }
    }
}
