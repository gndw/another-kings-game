use bevy_ecs::prelude::*;

use crate::components::*;
use crate::resources::GameDate;

pub fn sowing_fields(
    date: Res<GameDate>,
    mut buildings: Query<(&BuildingOfKind, &mut BuildingCrop)>,
    kinds: Query<&BuildingKindSeason>,
) {
    for (of_kind, mut crop) in &mut buildings {
        // On its sowing date, a seasonal building begins a new crop. One that isn't there that day
        // grows nothing until the next.
        let Ok(season) = kinds.get(of_kind.0) else { continue };
        if date.year_day() == season.sow {
            *crop = BuildingCrop::Growing { worked: 0.0 };
        }
    }
}
