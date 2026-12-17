use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use super::ForestTree;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForestId(pub String);

#[derive(Component, Debug, Clone)]
pub struct ForestName(pub String);

#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub enum ForestKind {
    #[default]
    Broadleaf,
    Pine,
}

#[derive(Component, Debug, Clone, Default)]
pub struct ForestTrees(pub Vec<ForestTree>);
