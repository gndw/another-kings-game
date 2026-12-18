use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

#[derive(SystemParam)]
pub struct TownRules<'w, 's> {
    settlements: Query<'w, 's, (Option<&'static SettlementKingdom>, Option<&'static SettlementRules>, &'static SettlementBuildings)>,
    kingdoms: Query<'w, 's, (&'static KingdomRules, Option<&'static KingdomPacts>)>,
    halls: Query<'w, 's, (&'static BuildingOfKind, &'static BuildingEnabled, &'static BuildingStaff)>,
    trading: Query<'w, 's, (), With<BuildingKindTradingHall>>,
}

impl TownRules<'_, '_> {
    pub fn of(&self, settlement: Entity, resource: Entity) -> &[StockRule] {
        let Ok((kingdom, own, _)) = self.settlements.get(settlement) else { return &[] };
        if let Some(rules) = own.and_then(|o| o.0.get(&resource)) {
            return rules;
        }
        kingdom.and_then(|k| self.kingdoms.get(k.0).ok()).and_then(|(rules, _)| rules.0.get(&resource)).map_or(&[], |r| r.as_slice())
    }

    pub fn resources(&self, settlement: Entity) -> Vec<Entity> {
        let Ok((kingdom, own, _)) = self.settlements.get(settlement) else { return Vec::new() };
        let mut all: Vec<Entity> = own.into_iter().flat_map(|o| o.0.keys().copied()).collect();
        all.extend(kingdom.and_then(|k| self.kingdoms.get(k.0).ok()).into_iter().flat_map(|(rules, _)| rules.0.keys().copied()));
        all.sort();
        all.dedup();
        all
    }

    pub fn kingdom(&self, settlement: Entity) -> Option<Entity> {
        self.settlements.get(settlement).ok()?.0.map(|k| k.0)
    }

    pub fn partners(&self, a: Entity, b: Entity) -> bool {
        match (self.kingdom(a), self.kingdom(b)) {
            (Some(x), Some(y)) if x == y => true,
            (Some(x), Some(y)) => self.kingdoms.get(x).ok().and_then(|(_, p)| p).is_some_and(|p| p.0.contains(&y)),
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
