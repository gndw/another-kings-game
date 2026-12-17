use bevy_ecs::prelude::*;

use super::MarshReed;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MarshId(pub String);

#[derive(Component, Debug, Clone, Default)]
pub struct MarshReeds(pub Vec<MarshReed>);
