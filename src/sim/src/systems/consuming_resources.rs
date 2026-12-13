use bevy_ecs::prelude::*;

use crate::components::*;
use crate::messages::{Action, ActionMessage};

pub fn consuming_resources(
    mut log: MessageWriter<ActionMessage>,
    mut buildings: Query<(
        Entity,
        &BuildingOfKind,
        &BuildingCount,
        &BuildingStaff,
        &mut BuildingInternalStorage,
        &mut BuildingSupplied,
        Option<&mut BuildingEfficiency>,
    )>,
    kinds: Query<&BuildingKindConsumes>,
) {
    for (building, of_kind, count, staff, mut storage, mut supplied, efficiency) in &mut buildings {
        // Without workers it uses up nothing.
        let Ok(consumes) = kinds.get(of_kind.0) else { continue };
        if staff.share() == 0.0 {
            continue;
        }

        // Use up what it consumes today from its internal storage, as far as it holds it, and keep the
        // smallest share it had of any need.
        let mut share = 1.0f32;
        let mut used = Vec::new();
        for (r, n) in daily_needs(Some(consumes), count.0) {
            let got = storage.take(r, n);
            share = share.min(got as f32 / n as f32);
            used.push((r, got));
        }
        supplied.0 = share;
        log.write_batch(ActionMessage::of(building, used, Action::Consumed));

        // Short of any of it, its workers get that much less done today.
        if let Some(mut efficiency) = efficiency {
            efficiency.0 *= share;
        }
    }
}
