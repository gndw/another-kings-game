use bevy_ecs::prelude::*;

use super::Point;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RoadId(pub String);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadDays(pub u32);

#[derive(Component, Debug, Clone, Copy)]
pub struct RoadEnds(pub [Entity; 2]);

#[derive(Component, Debug, Clone, Default)]
pub struct RoadPath(pub Vec<Point>);
