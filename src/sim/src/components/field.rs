use bevy_ecs::prelude::*;

use super::FieldPlot;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FieldId(pub String);

#[derive(Component, Debug, Clone, Default)]
pub struct FieldPlots(pub Vec<FieldPlot>);
