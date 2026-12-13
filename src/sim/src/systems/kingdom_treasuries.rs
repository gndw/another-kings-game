//! Not a system: how systems that move money reach the treasury behind a settlement.

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;

use crate::components::*;

#[derive(SystemParam)]
pub struct KingdomTreasuries<'w, 's> {
    kingdoms: Query<'w, 's, &'static SettlementKingdom>,
    capitals: Query<'w, 's, &'static KingdomCapital>,
    buildings: Query<'w, 's, &'static SettlementBuildings>,
    treasuries: Query<'w, 's, &'static mut BuildingTreasury>,
}

impl KingdomTreasuries<'_, '_> {
    /// The treasury of the kingdom that holds `settlement`, in its capital's steward's office; `None` if
    /// no kingdom holds it.
    pub fn of(&mut self, settlement: Entity) -> Option<Mut<'_, BuildingTreasury>> {
        let kingdom = self.kingdoms.get(settlement).ok()?.0;
        let capital = self.capitals.get(kingdom).ok()?.0;
        let office = self.buildings.get(capital).ok()?.iter().find(|&b| self.treasuries.contains(b))?;
        self.treasuries.get_mut(office).ok()
    }
}
