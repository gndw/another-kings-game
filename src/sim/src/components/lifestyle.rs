use bevy_ecs::prelude::*;

use super::ResourceAmount;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct LifestyleId(pub String);

#[derive(Component, Debug, Clone)]
pub struct LifestyleName(pub String);

#[derive(Component, Debug, Clone)]
pub struct LifestyleColor(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct LifestyleEfficiency(pub f32);

#[derive(Component, Debug, Clone, Default)]
pub struct LifestyleNeeds(pub Vec<SizeNeeds>);

impl LifestyleNeeds {
    pub fn of(&self, size: u32) -> &[ResourceAmount] {
        self.0.iter().find(|s| s.size == size).map_or(&[], |s| &s.needs)
    }
}

#[derive(Debug, Clone)]
pub struct SizeNeeds {
    pub size: u32,
    pub needs: Vec<ResourceAmount>,
}
