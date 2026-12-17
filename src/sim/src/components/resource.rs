use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResourceId(pub String);

#[derive(Component, Debug, Clone)]
pub struct ResourceName(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceOrder(pub usize);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourcePrice(pub u64);

#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ResourceRot(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceAmount {
    pub resource: Entity,
    pub amount: u32,
}
