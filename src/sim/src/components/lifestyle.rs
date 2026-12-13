//! A lifestyle of a population class, from `populations.ron` (modest, poor…): how a household lives,
//! what that takes each day, and how well its worker works.

use bevy_ecs::prelude::*;

use super::ResourceAmount;

/// Stable id from `populations.ron` (e.g. `"modest"`), unique within its class.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LifestyleId(pub String);

#[derive(Component, Debug, Clone)]
pub struct LifestyleName(pub String);

/// The colour the UI shows it in, as `#rrggbb`.
#[derive(Component, Debug, Clone)]
pub struct LifestyleColor(pub String);

/// How well a worker works when its household has everything this lifestyle needs: 1 is a full day's
/// work.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct LifestyleEfficiency(pub f32);

/// What a household living this way needs each day, by its size: every size it can have, smallest first.
#[derive(Component, Debug, Clone, Default)]
pub struct LifestyleNeeds(pub Vec<SizeNeeds>);

impl LifestyleNeeds {
    /// What a household of `size` people needs each day; nothing for a size that isn't listed.
    pub fn of(&self, size: u32) -> &[ResourceAmount] {
        self.0.iter().find(|s| s.size == size).map_or(&[], |s| &s.needs)
    }
}

/// What a household of `size` people needs each day.
#[derive(Debug, Clone)]
pub struct SizeNeeds {
    pub size: u32,
    pub needs: Vec<ResourceAmount>,
}
