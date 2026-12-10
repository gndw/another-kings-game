//! Shapes of the records in `assets/map/*.ron`, and how they are loaded, checked and spawned.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::components::*;

pub const LANDS_FILE: &str = "lands.ron";
pub const SETTLEMENTS_FILE: &str = "settlements.ron";
pub const TERRAINS_FILE: &str = "terrains.ron";

#[derive(Debug)]
pub enum DataError {
    Io(String, std::io::Error),
    Parse(String, ron::error::SpannedError),
    Invalid(Vec<String>),
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataError::Io(file, e) => write!(f, "cannot read {file}: {e}"),
            DataError::Parse(file, e) => write!(f, "cannot parse {file}: {e}"),
            DataError::Invalid(problems) => {
                writeln!(f, "invalid map:")?;
                for p in problems {
                    writeln!(f, "  - {p}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for DataError {}

/// Everything in `assets/map/`.
#[derive(Debug, Clone)]
pub struct DataDef {
    pub terrains: Vec<TerrainDef>,
    pub lands: Vec<LandDef>,
    pub settlements: Vec<SettlementDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TerrainDef {
    pub id: String,
    pub name: String,
    /// Map fill, `#rrggbb`.
    pub color: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LandDef {
    pub id: String,
    pub name: String,
    /// The `id` of a terrain in `terrains.ron`.
    pub terrain: String,
    pub territory: Vec<Polygon>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettlementDef {
    pub id: String,
    pub name: String,
    /// The `id` of the land it sits in.
    pub land: String,
    pub position: Point,
}

impl DataDef {
    /// Parse map files from their text content.
    pub fn from_ron(terrains_ron: &str, lands_ron: &str, settlements_ron: &str) -> Result<Self, DataError> {
        let terrains =
            ron::from_str(terrains_ron).map_err(|e| DataError::Parse(TERRAINS_FILE.into(), e))?;
        let lands = ron::from_str(lands_ron).map_err(|e| DataError::Parse(LANDS_FILE.into(), e))?;
        let settlements = ron::from_str(settlements_ron)
            .map_err(|e| DataError::Parse(SETTLEMENTS_FILE.into(), e))?;
        let map = DataDef { terrains, lands, settlements };
        map.validate()?;
        Ok(map)
    }

    /// Load `terrains.ron`, `lands.ron` and `settlements.ron` from a directory.
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, DataError> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.as_ref().join(name)).map_err(|e| DataError::Io(name.into(), e))
        };
        Self::from_ron(&read(TERRAINS_FILE)?, &read(LANDS_FILE)?, &read(SETTLEMENTS_FILE)?)
    }

    /// Catch hand-editing mistakes early, reporting every problem at once.
    pub fn validate(&self) -> Result<(), DataError> {
        let mut problems = Vec::new();

        let mut terrain_ids = HashSet::new();
        for t in &self.terrains {
            if !terrain_ids.insert(t.id.as_str()) {
                problems.push(format!("duplicate terrain id `{}`", t.id));
            }
            let hex = t.color.strip_prefix('#').unwrap_or("");
            if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                problems.push(format!("terrain `{}` color `{}` is not `#rrggbb`", t.id, t.color));
            }
        }

        let mut lands_by_id = HashMap::new();
        for land in &self.lands {
            if lands_by_id.insert(land.id.as_str(), land).is_some() {
                problems.push(format!("duplicate land id `{}`", land.id));
            }
            if !terrain_ids.contains(land.terrain.as_str()) {
                problems.push(format!("land `{}` refers to unknown terrain `{}`", land.id, land.terrain));
            }
            if land.territory.is_empty() {
                problems.push(format!("land `{}` has no territory", land.id));
            }
            for (i, poly) in land.territory.iter().enumerate() {
                if poly.outer.len() < 3 {
                    problems.push(format!("land `{}` polygon {i} has fewer than 3 points", land.id));
                }
            }
        }

        let mut settlement_ids = HashSet::new();
        let mut occupied_lands = HashMap::new();
        for s in &self.settlements {
            if !settlement_ids.insert(s.id.as_str()) {
                problems.push(format!("duplicate settlement id `{}`", s.id));
            }
            let Some(land) = lands_by_id.get(s.land.as_str()) else {
                problems.push(format!("settlement `{}` refers to unknown land `{}`", s.id, s.land));
                continue;
            };
            if let Some(other) = occupied_lands.insert(s.land.as_str(), s.id.as_str()) {
                problems.push(format!(
                    "land `{}` has more than one settlement (`{other}`, `{}`)",
                    s.land, s.id
                ));
            }
            if !land.territory.iter().any(|p| polygon_contains(p, s.position)) {
                problems.push(format!(
                    "settlement `{}` at {:?} is outside its land `{}`",
                    s.id, s.position, s.land
                ));
            }
        }

        if problems.is_empty() { Ok(()) } else { Err(DataError::Invalid(problems)) }
    }

    /// Spawn one entity per terrain, land and settlement.
    pub fn spawn(&self, world: &mut World) {
        let mut terrain_entities = HashMap::new();
        for t in &self.terrains {
            let entity = world
                .spawn((TerrainId(t.id.clone()), TerrainName(t.name.clone()), TerrainColor(t.color.clone())))
                .id();
            terrain_entities.insert(t.id.as_str(), entity);
        }
        let mut land_entities = HashMap::new();
        for land in &self.lands {
            let entity = world
                .spawn((
                    LandId(land.id.clone()),
                    LandName(land.name.clone()),
                    LandTerrain(terrain_entities[land.terrain.as_str()]),
                    LandTerritory(land.territory.clone()),
                ))
                .id();
            land_entities.insert(land.id.as_str(), entity);
        }
        for s in &self.settlements {
            world.spawn((
                SettlementId(s.id.clone()),
                SettlementName(s.name.clone()),
                SettlementPosition(s.position),
                SettlementLocatedIn(land_entities[s.land.as_str()]),
            ));
        }
    }
}

/// Even-odd point-in-polygon test, honouring holes.
pub fn polygon_contains(poly: &Polygon, p: Point) -> bool {
    ring_contains(&poly.outer, p) && !poly.holes.iter().any(|h| ring_contains(h, p))
}

fn ring_contains(ring: &[Point], [x, y]: Point) -> bool {
    let mut inside = false;
    let mut j = ring.len() - 1;
    for i in 0..ring.len() {
        let [xi, yi] = ring[i];
        let [xj, yj] = ring[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}
