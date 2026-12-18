use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

#[derive(SystemParam)]
pub struct TownRules<'w, 's> {
    settlements: Query<'w, 's, (Option<&'static SettlementKingdom>, Option<&'static SettlementRules>, &'static SettlementBuildings)>,
    pacts: Query<'w, 's, &'static KingdomPacts>,
    halls: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingEnabled, &'static BuildingStaff)>,
    trading: Query<'w, 's, (), With<BuildingKindTradingHall>>,
}

impl TownRules<'_, '_> {
    pub fn of(&self, settlement: Entity, resource: Entity) -> &[StockRule] {
        self.settlements
            .get(settlement)
            .ok()
            .and_then(|(_, rules, _)| rules)
            .and_then(|r| r.0.get(&resource))
            .map_or(&[], |r| r.as_slice())
    }

    pub fn resources(&self, settlement: Entity) -> Vec<Entity> {
        self.settlements.get(settlement).ok().and_then(|(_, rules, _)| rules).map(|r| r.0.keys().copied().collect()).unwrap_or_default()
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
}
