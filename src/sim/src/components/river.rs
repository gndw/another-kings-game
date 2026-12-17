use bevy_ecs::prelude::*;

use super::RiverPoint;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RiverId(pub String);

#[derive(Component, Debug, Clone)]
pub struct RiverName(pub String);

#[derive(Component, Debug, Clone, Default)]
pub struct RiverPath(pub Vec<RiverPoint>);
