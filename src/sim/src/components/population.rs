use bevy_ecs::prelude::*;

#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PopulationId(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationName(pub String);

#[derive(Component, Debug, Clone)]
pub struct PopulationLifestyles(pub Vec<Entity>);

#[derive(Component, Debug, Clone, Copy)]
pub struct PopulationHappinessDays {
    pub decline: u32,
    pub recovery: u32,
}

impl PopulationLifestyles {
    pub fn worst(&self) -> Option<Entity> {
        self.0.last().copied()
    }
}
