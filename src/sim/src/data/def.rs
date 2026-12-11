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
pub const KINGDOMS_FILE: &str = "kingdoms.ron";
pub const ROADS_FILE: &str = "roads.ron";
pub const RIVERS_FILE: &str = "rivers.ron";
pub const MOUNTAINS_FILE: &str = "mountains.ron";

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
    pub kingdoms: Vec<KingdomDef>,
    pub roads: Vec<RoadDef>,
    pub rivers: Vec<RiverDef>,
    pub mountains: Vec<MountainDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TerrainDef {
    pub id: String,
    pub name: String,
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

#[derive(Debug, Clone, Deserialize)]
pub struct KingdomDef {
    pub id: String,
    pub name: String,
    /// The `id` of its capital settlement, which must sit on one of its lands.
    pub capital: String,
    /// The `id`s of the lands it holds. A land belongs to at most one kingdom.
    pub lands: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RoadDef {
    /// The `id`s of the two settlements it joins.
    pub from: String,
    pub to: String,
    /// The hand-drawn points between the two settlements, in order, in map units.
    #[serde(default)]
    pub path: Vec<Point>,
}

impl RoadDef {
    pub fn id(&self) -> String {
        format!("{}~{}", self.from, self.to)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiverDef {
    pub id: String,
    pub name: String,
    /// Source to mouth, as `(x, y, width)` in map units. All but the last point (the mouth) are on land.
    pub path: Vec<RiverPoint>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MountainDef {
    /// The middle of its foot (base line), in map units; on land. The peak rises above it.
    pub position: Point,
    pub width: f32,
    /// Foot to peak.
    pub height: f32,
}

/// The text of every map file, for [`DataDef::from_ron`].
#[derive(Debug, Clone, Copy)]
pub struct DataSources<'a> {
    pub terrains: &'a str,
    pub lands: &'a str,
    pub settlements: &'a str,
    pub kingdoms: &'a str,
    pub roads: &'a str,
    pub rivers: &'a str,
    pub mountains: &'a str,
}

fn parse<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> Result<T, DataError> {
    ron::from_str(text).map_err(|e| DataError::Parse(file.into(), e))
}

impl DataDef {
    /// Parse map files from their text content.
    pub fn from_ron(src: DataSources<'_>) -> Result<Self, DataError> {
        let map = DataDef {
            terrains: parse(TERRAINS_FILE, src.terrains)?,
            lands: parse(LANDS_FILE, src.lands)?,
            settlements: parse(SETTLEMENTS_FILE, src.settlements)?,
            kingdoms: parse(KINGDOMS_FILE, src.kingdoms)?,
            roads: parse(ROADS_FILE, src.roads)?,
            rivers: parse(RIVERS_FILE, src.rivers)?,
            mountains: parse(MOUNTAINS_FILE, src.mountains)?,
        };
        map.validate()?;
        Ok(map)
    }

    /// Load every map file (`terrains.ron`, `lands.ron`, …) from a directory.
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, DataError> {
        let read = |name: &str| {
            std::fs::read_to_string(dir.as_ref().join(name)).map_err(|e| DataError::Io(name.into(), e))
        };
        Self::from_ron(DataSources {
            terrains: &read(TERRAINS_FILE)?,
            lands: &read(LANDS_FILE)?,
            settlements: &read(SETTLEMENTS_FILE)?,
            kingdoms: &read(KINGDOMS_FILE)?,
            roads: &read(ROADS_FILE)?,
            rivers: &read(RIVERS_FILE)?,
            mountains: &read(MOUNTAINS_FILE)?,
        })
    }

    /// Catch hand-editing mistakes early, reporting every problem at once.
    pub fn validate(&self) -> Result<(), DataError> {
        let mut problems = Vec::new();

        let mut terrain_ids = HashSet::new();
        for t in &self.terrains {
            if !terrain_ids.insert(t.id.as_str()) {
                problems.push(format!("duplicate terrain id `{}`", t.id));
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
            // One land, one settlement: they share a name.
            if land.name != s.name {
                problems.push(format!(
                    "settlement `{}` is named `{}` but its land `{}` is named `{}`; they must match",
                    s.id, s.name, s.land, land.name
                ));
            }
        }

        let settlements_by_id: HashMap<_, _> = self.settlements.iter().map(|s| (s.id.as_str(), s)).collect();
        let mut kingdom_ids = HashSet::new();
        let mut claimed_lands = HashMap::new();
        for k in &self.kingdoms {
            if !kingdom_ids.insert(k.id.as_str()) {
                problems.push(format!("duplicate kingdom id `{}`", k.id));
            }
            if k.lands.is_empty() {
                problems.push(format!("kingdom `{}` has no lands", k.id));
            }
            for land in &k.lands {
                if !lands_by_id.contains_key(land.as_str()) {
                    problems.push(format!("kingdom `{}` refers to unknown land `{land}`", k.id));
                } else if let Some(other) = claimed_lands.insert(land.as_str(), k.id.as_str()) {
                    if other == k.id {
                        problems.push(format!("kingdom `{}` lists land `{land}` twice", k.id));
                    } else {
                        problems.push(format!("land `{land}` is held by two kingdoms (`{other}`, `{}`)", k.id));
                    }
                }
            }
            match settlements_by_id.get(k.capital.as_str()) {
                None => problems.push(format!("kingdom `{}` capital is unknown settlement `{}`", k.id, k.capital)),
                Some(s) if !k.lands.contains(&s.land) => problems.push(format!(
                    "kingdom `{}` capital `{}` is on land `{}`, which the kingdom does not hold",
                    k.id, k.capital, s.land
                )),
                Some(_) => {}
            }
        }

        let mut road_pairs = HashSet::new();
        for r in &self.roads {
            for end in [&r.from, &r.to] {
                if !settlements_by_id.contains_key(end.as_str()) {
                    problems.push(format!("road `{}` refers to unknown settlement `{end}`", r.id()));
                }
            }
            if r.from == r.to {
                problems.push(format!("road `{}` joins a settlement to itself", r.id()));
            }
            // Roads are two-way, so `a~b` and `b~a` are the same road.
            let pair = if r.from < r.to { (r.from.as_str(), r.to.as_str()) } else { (r.to.as_str(), r.from.as_str()) };
            if !road_pairs.insert(pair) {
                problems.push(format!("road between `{}` and `{}` is listed twice", r.from, r.to));
            }
            for (i, &p) in r.path.iter().enumerate() {
                if !self.lands.iter().any(|l| l.territory.iter().any(|poly| polygon_contains(poly, p))) {
                    problems.push(format!("road `{}` path point {i} {p:?} is not on land", r.id()));
                }
            }
        }

        let on_land = |p: Point| self.lands.iter().any(|l| l.territory.iter().any(|poly| polygon_contains(poly, p)));
        let mut river_ids = HashSet::new();
        for r in &self.rivers {
            if !river_ids.insert(r.id.as_str()) {
                problems.push(format!("duplicate river id `{}`", r.id));
            }
            if r.path.len() < 2 {
                problems.push(format!("river `{}` has fewer than 2 points", r.id));
            }
            let mouth = r.path.len().saturating_sub(1);
            for (i, &[x, y, width]) in r.path.iter().enumerate() {
                if !(width > 0.0) {
                    problems.push(format!("river `{}` point {i} has width {width}; it must be above 0", r.id));
                }
                // The mouth may reach into the sea, so the river meets the coast.
                if i < mouth && !on_land([x, y]) {
                    problems.push(format!("river `{}` point {i} ({x}, {y}) is not on land", r.id));
                }
            }
        }

        for (i, m) in self.mountains.iter().enumerate() {
            if !(m.width > 0.0 && m.height > 0.0) {
                problems.push(format!("mountain {i} at {:?} has width {} and height {}; both must be above 0", m.position, m.width, m.height));
            }
            if !on_land(m.position) {
                problems.push(format!("mountain {i} at {:?} is not on land", m.position));
            }
        }

        if problems.is_empty() { Ok(()) } else { Err(DataError::Invalid(problems)) }
    }

    /// Spawn one entity per terrain, land, settlement, kingdom, road, river and mountain.
    pub fn spawn(&self, world: &mut World) {
        let mut terrain_entities = HashMap::new();
        for t in &self.terrains {
            let entity = world
                .spawn((TerrainId(t.id.clone()), TerrainName(t.name.clone())))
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
        let mut settlement_entities = HashMap::new();
        for s in &self.settlements {
            let entity = world
                .spawn((
                    SettlementId(s.id.clone()),
                    SettlementName(s.name.clone()),
                    SettlementPosition(s.position),
                    SettlementLocatedIn(land_entities[s.land.as_str()]),
                ))
                .id();
            settlement_entities.insert(s.id.as_str(), entity);
        }
        for k in &self.kingdoms {
            let kingdom = world
                .spawn((
                    KingdomId(k.id.clone()),
                    KingdomName(k.name.clone()),
                    KingdomCapital(settlement_entities[k.capital.as_str()]),
                ))
                .id();
            for land in &k.lands {
                world.entity_mut(land_entities[land.as_str()]).insert(LandKingdom(kingdom));
            }
            // A kingdom starts out holding every settlement on its lands.
            for s in self.settlements.iter().filter(|s| k.lands.contains(&s.land)) {
                world.entity_mut(settlement_entities[s.id.as_str()]).insert(SettlementKingdom(kingdom));
            }
        }
        let position = |id: &str| self.settlements.iter().find(|s| s.id == id).map(|s| s.position);
        for r in &self.roads {
            // The full line: the first settlement, the hand-drawn path, then the second settlement.
            let mut line = Vec::with_capacity(r.path.len() + 2);
            line.extend(position(&r.from));
            line.extend(r.path.iter().copied());
            line.extend(position(&r.to));
            world.spawn((
                RoadId(r.id()),
                RoadEnds([settlement_entities[r.from.as_str()], settlement_entities[r.to.as_str()]]),
                RoadPath(line),
            ));
        }
        for r in &self.rivers {
            world.spawn((RiverId(r.id.clone()), RiverName(r.name.clone()), RiverPath(r.path.clone())));
        }
        for m in &self.mountains {
            world.spawn((MountainPosition(m.position), MountainSize { width: m.width, height: m.height }));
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
