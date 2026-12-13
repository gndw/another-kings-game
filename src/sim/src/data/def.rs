//! Shapes of the records in the RON files: the definitions in `assets/def`, which never change during a
//! game, and the state a game starts from in `assets/states/<name>` (`start.ron`,
//! `settlements.ron`, `households.ron`, `kingdoms.ron`, `roads.ron`, `histories.ron`).
//! Of the definitions, `map.ron` holds the lands and their scenery;
//! `grounds.ron`, `currencies.ron`, `resources.ron`, `populations.ron` and `buildings.ron` the economy's definitions;
//! `calendar.ron` the calendar and clock. And how they are loaded, checked and spawned.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::path::Path;

use bevy_ecs::prelude::*;
use serde::Deserialize;

use crate::components::*;
use crate::resources::{Calendar, CalendarMonth, Coinage, ConvoysSent, GameClock, GameDate, Routes, YearDay};


pub const MAP_FILE: &str = "map.ron";
pub const SETTLEMENTS_FILE: &str = "settlements.ron";
pub const HOUSEHOLDS_FILE: &str = "households.ron";
pub const HISTORIES_FILE: &str = "histories.ron";
pub const KINGDOMS_FILE: &str = "kingdoms.ron";
pub const START_FILE: &str = "start.ron";
pub const ROADS_FILE: &str = "roads.ron";
pub const GROUNDS_FILE: &str = "grounds.ron";
pub const CURRENCIES_FILE: &str = "currencies.ron";
pub const RESOURCES_FILE: &str = "resources.ron";
pub const POPULATIONS_FILE: &str = "populations.ron";
pub const BUILDINGS_FILE: &str = "buildings.ron";
pub const CALENDAR_FILE: &str = "calendar.ron";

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

/// The definitions (`assets/def`) and the state the game starts from, all together.
#[derive(Debug, Clone)]
pub struct DataDef {
    pub calendar: CalendarDef,
    pub grounds: Vec<GroundDef>,
    pub currencies: Vec<CurrencyDef>,
    pub resources: Vec<ResourceDef>,
    pub populations: Vec<PopulationDef>,
    pub buildings: Vec<BuildingDef>,
    pub lands: Vec<LandDef>,
    pub start: StartDef,
    pub settlements: Vec<SettlementDef>,
    pub households: Vec<HouseholdDef>,
    pub histories: Vec<HistoryDef>,
    pub kingdoms: Vec<KingdomDef>,
    pub roads: Vec<RoadDef>,
    pub rivers: Vec<RiverDef>,
    pub mountains: Vec<MountainDef>,
    pub forests: Vec<ForestDef>,
    pub hills: Vec<HillDef>,
    pub marshes: Vec<MarshDef>,
    pub fields: Vec<FieldDef>,
}

/// `map.ron`: the lands and the scenery drawn on them.
#[derive(Debug, Clone, Deserialize)]
pub struct MapDef {
    pub lands: Vec<LandDef>,
    #[serde(default)]
    pub rivers: Vec<RiverDef>,
    #[serde(default)]
    pub mountains: Vec<MountainDef>,
    #[serde(default)]
    pub hills: Vec<HillDef>,
    #[serde(default)]
    pub forests: Vec<ForestDef>,
    #[serde(default)]
    pub marshes: Vec<MarshDef>,
    #[serde(default)]
    pub fields: Vec<FieldDef>,
}

/// `calendar.ron`: the months of the year and the speeds.
#[derive(Debug, Clone, Deserialize)]
pub struct CalendarDef {
    /// Days per second, slowest first.
    pub speeds: Vec<u32>,
    pub months: Vec<CalendarMonth>,
}

/// `start.ron`: the first day of the game.
#[derive(Debug, Clone, Deserialize)]
pub struct StartDef {
    pub date: GameDate,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GroundDef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CurrencyDef {
    pub id: String,
    pub name: String,
    /// The colour of its icon in the UI, as `#rrggbb`.
    pub color: String,
    /// What one coin is worth, in the smallest coin.
    pub value: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResourceDef {
    pub id: String,
    pub name: String,
    /// What one of it is worth: how many coins of each currency, by `id`.
    pub price: BTreeMap<String, u64>,
    /// The share of a stock that rots in a year in well-kept storehouses, from 0 (the default) to 1.
    #[serde(default)]
    pub rots_a_year: f32,
}

/// A population class: how its households live.
#[derive(Debug, Clone, Deserialize)]
pub struct PopulationDef {
    pub id: String,
    pub name: String,
    pub lifestyles: Vec<LifestyleDef>,
}

/// A way households of a population class can live.
#[derive(Debug, Clone, Deserialize)]
pub struct LifestyleDef {
    pub id: String,
    pub name: String,
    /// What the UI shows it in, as `#rrggbb`.
    pub color: String,
    /// How well a worker works when its household has all it needs: 1 is a full day's work.
    pub efficiency: f32,
    /// Every size a household can have, with what one that size needs each day.
    pub households: Vec<HouseholdNeedsDef>,
}

/// What a household of `size` people needs each day.
#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdNeedsDef {
    pub size: u32,
    pub needs: Vec<ResourceAmountDef>,
}

/// Some workers of a population class, by `id`, one from each household.
#[derive(Debug, Clone, Deserialize)]
pub struct WorkersDef {
    pub population: String,
    pub count: u32,
    /// How many more it may take on for a while; only for a carters' yard.
    #[serde(default)]
    pub extra: u32,
    /// What each is paid a day: how many coins of each currency, by `id`.
    pub wage: BTreeMap<String, u64>,
}

/// An amount of a resource, by `id`: what a building produces, consumes or costs.
#[derive(Debug, Clone, Deserialize)]
pub struct ResourceAmountDef {
    pub resource: String,
    pub amount: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BuildingDef {
    pub id: String,
    pub name: String,
    /// What it is for, shown to the player.
    pub description: String,
    /// Whether it stands on a ground of its land. If so it has `ground` and `acres`; if not,
    /// neither.
    pub is_need_ground: bool,
    /// The `id` of the ground it stands on.
    #[serde(default)]
    pub ground: Option<String>,
    /// Acres of its ground it takes.
    #[serde(default)]
    pub acres: Option<u32>,
    /// How much it stores, all resources together; only storage buildings have it.
    #[serde(default)]
    pub capacity: Option<u32>,
    /// For the storage building that keeps its town's reserves: how many days of the town's needs.
    #[serde(default)]
    pub reserve_days: Option<u32>,
    /// Next to `reserve_days`: the most of the storehouses' capacity (0 to 1) that goods the town keeps no
    /// reserve of may fill.
    #[serde(default)]
    pub unneeded_goods_share: Option<f32>,
    /// For the carters' yard: the carts that move goods between the town's buildings, one for each worker.
    #[serde(default)]
    pub carts: Option<CartsDef>,
    /// For the steward's office: how many carts on the road one can direct at once, with all its workers at
    /// efficiency 1.
    #[serde(default)]
    pub directs_carts: Option<u32>,
    /// Whether it is the steward's office, which runs a kingdom's trade between its towns.
    #[serde(default)]
    pub stewards: bool,
    /// For the market, where the town's households buy what they need.
    #[serde(default)]
    pub market: Option<MarketDef>,
    /// For a port: how it trades overseas.
    #[serde(default)]
    pub port: Option<PortDef>,
    /// What it produces at a time: a batch every `per_days`, or a harvest a year if it has a
    /// `season`. It has exactly one of the two if it produces, else neither.
    #[serde(default)]
    pub produces: Vec<ResourceAmountDef>,
    #[serde(default)]
    pub per_days: Option<u32>,
    #[serde(default)]
    pub season: Option<SeasonDef>,
    /// What it consumes each day to work.
    #[serde(default)]
    pub consumes: Vec<ResourceAmountDef>,
    /// Who works it, from the settlement's households.
    #[serde(default)]
    pub workers: Vec<WorkersDef>,
    /// What it takes to build one.
    pub building_requirements: RequirementsDef,
    /// Whether the player can build more of it.
    #[serde(default)]
    pub is_buildable: bool,
}

/// What it takes to build one of a kind of building: `days` of work by all its `workers`, once the
/// `materials` are there.
#[derive(Debug, Clone, Deserialize)]
pub struct RequirementsDef {
    pub days: u32,
    pub workers: Vec<WorkersDef>,
    #[serde(default)]
    pub materials: Vec<ResourceAmountDef>,
}

/// The carts of a carters' yard: how many goods one takes at a time, driven by a worker of efficiency 1,
/// and how many times a day it goes back and forth within its town.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct CartsDef {
    pub load: u32,
    pub trips_per_day: u32,
    /// When its own carts would need longer to collect what waits, it takes on extra workers, for at least
    /// `hire_for_days`.
    pub clear_within_days: u32,
    pub hire_for_days: u32,
    /// The share of its own carts that never leave town, and the share of the others that may take goods to a
    /// port.
    pub home_share: f32,
    pub export_share: f32,
}

/// A market: how many goods one can sell a day, with all its workers at efficiency 1, and how many its
/// shelves hold.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct MarketDef {
    pub sales_per_day: u32,
    pub shelves: u32,
}

/// How a port trades overseas: the goods one ships a day, and the shares of a resource's price it
/// sells at, buys at, and pays other kingdoms for goods it resells.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PortDef {
    pub cargo_per_day: u32,
    pub sells_at: f64,
    pub buys_at: f64,
    pub resale_at: f64,
}

/// When a seasonal building sows and harvests, every year.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SeasonDef {
    pub sow: YearDay,
    /// The first day of the harvest, which takes `harvest_days`.
    pub harvest: YearDay,
    pub harvest_days: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LandDef {
    pub id: String,
    pub name: String,
    /// Acres of each ground it holds, by ground `id`.
    #[serde(default)]
    pub grounds: BTreeMap<String, u32>,
    pub territory: Vec<Polygon>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettlementDef {
    pub id: String,
    pub name: String,
    /// The `id` of the land it sits in.
    pub land: String,
    pub position: Point,
    /// What it has built.
    #[serde(default)]
    pub buildings: Vec<SettlementBuildingDef>,
}

/// What a building did before the game starts, from `histories.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct HistoryDef {
    /// The `id` of the settlement the building stands in.
    pub settlement: String,
    /// The `id` of its kind, one its settlement has.
    pub building: String,
    /// One for each day, oldest first; the last is the day the game starts on. At most a year.
    pub days: Vec<HistoryDayDef>,
}

/// What a building did on one day: the fields of `BuildingDay`, resources and coins by `id`.
#[derive(Debug, Clone, Deserialize)]
pub struct HistoryDayDef {
    #[serde(default)]
    pub efficiency: Option<f32>,
    #[serde(default)]
    pub produced: BTreeMap<String, u32>,
    #[serde(default)]
    pub consumed: BTreeMap<String, u32>,
    #[serde(default)]
    pub rotted: BTreeMap<String, u32>,
    #[serde(default)]
    pub sold: BTreeMap<String, u32>,
    #[serde(default)]
    pub earned: BTreeMap<String, u64>,
    #[serde(default)]
    pub bought: BTreeMap<String, u32>,
    #[serde(default)]
    pub spent: BTreeMap<String, u64>,
    /// The goods it moved out of how many it could.
    #[serde(default)]
    pub moved: Option<(u32, u32)>,
    #[serde(default)]
    pub stock_change: BTreeMap<String, i64>,
    /// What its town received, from its own kingdom, other kingdoms and overseas, and what it sent away.
    #[serde(default)]
    pub from_kingdom: BTreeMap<String, u32>,
    #[serde(default)]
    pub from_abroad: BTreeMap<String, u32>,
    #[serde(default)]
    pub from_overseas: BTreeMap<String, u32>,
    #[serde(default)]
    pub sent: BTreeMap<String, u32>,
}

/// A household, from `households.ron`.
#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdDef {
    /// The `id` of the settlement it lives in.
    pub settlement: String,
    /// The `id` of its population class.
    pub class: String,
    /// One of the sizes its class lists.
    pub size: u32,
    /// The `id` of one of its class's lifestyles.
    pub lifestyle: String,
    /// The `id` of the kind of building it works in, one its settlement has; none if left out.
    #[serde(default)]
    pub job: Option<String>,
    /// The goods it owns, by resource `id`.
    #[serde(default)]
    pub inventory: BTreeMap<String, u32>,
    /// The money it has: how many coins of each currency, by `id`.
    #[serde(default)]
    pub coins: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettlementBuildingDef {
    /// The `id` of a building in `buildings.ron`.
    pub kind: String,
    /// How many of them; 1 if left out.
    #[serde(default = "one")]
    pub count: u32,
    /// For a seasonal building: full days of work already done on the crop growing when the game
    /// starts. Left out, nothing was sown.
    #[serde(default)]
    pub worked_days: Option<u32>,
    /// For the steward's office: the coins its kingdom starts with, how many of each currency
    /// by `id`; none if left out.
    #[serde(default)]
    pub treasury: Option<BTreeMap<String, u64>>,
    /// The goods it starts with, by resource `id`; only storage buildings (with `capacity`) have
    /// one, and it must fit in the building.
    #[serde(default)]
    pub stockpile: BTreeMap<String, u32>,
    /// For the market: the goods on its shelves, by resource `id`.
    #[serde(default)]
    pub shelves: BTreeMap<String, u32>,
    /// For the carters' yard: its carts that are on the road to other towns with goods, or to fetch some.
    #[serde(default)]
    pub convoys: Vec<ConvoyDef>,
}

/// Some of a yard's carts, under way when the game starts. Their goods aren't in any stockpile.
#[derive(Debug, Clone, Deserialize)]
pub struct ConvoyDef {
    pub errand: ConvoyErrand,
    /// The `id` of the settlement they were sent to.
    pub to: String,
    pub carts: u32,
    /// What they carry or fetch, by `id`, and how much of it.
    pub resource: String,
    pub amount: u32,
    /// How many days ago they left. The goods haven't arrived yet.
    pub day: u32,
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
    /// How many days a cart takes from one to the other.
    pub days: u32,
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
    /// Source to mouth, as `(x, y, width)` in map units. All on land but the mouth and, for a river
    /// flowing out of a lake, the source.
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

#[derive(Debug, Clone, Deserialize)]
pub struct ForestDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: ForestKind,
    /// `(x, y, size)` per tree: the foot of its trunk (on land) and its height, in map units.
    pub trees: Vec<ForestTree>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HillDef {
    /// The middle of its foot, in map units; on land. Its top rises above it.
    pub position: Point,
    pub width: f32,
    /// Foot to top.
    pub height: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarshDef {
    pub id: String,
    /// `(x, y, size)` per reed tuft: its foot (on land) and its height, in map units.
    pub reeds: Vec<MarshReed>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FieldDef {
    pub id: String,
    /// `(x, y, width, height, angle)` per plot: its centre (on land), size and turn in degrees.
    pub plots: Vec<FieldPlot>,
}

fn one() -> u32 {
    1
}

/// The files of a state: what a game starts from. The definitions are the same for every state.
#[derive(Debug, Clone)]
pub struct StateFiles {
    pub start: String,
    pub settlements: String,
    pub households: String,
    pub histories: String,
    pub kingdoms: String,
    pub roads: String,
}

impl StateFiles {
    /// Read them from a state's folder, which must have them all.
    pub fn read(dir: impl AsRef<Path>) -> Result<Self, DataError> {
        let read = |file: &str| read(dir.as_ref(), file);
        Ok(StateFiles {
            start: read(START_FILE)?,
            settlements: read(SETTLEMENTS_FILE)?,
            households: read(HOUSEHOLDS_FILE)?,
            histories: read(HISTORIES_FILE)?,
            kingdoms: read(KINGDOMS_FILE)?,
            roads: read(ROADS_FILE)?,
        })
    }
}

fn read(dir: &Path, file: &str) -> Result<String, DataError> {
    let path = dir.join(file);
    std::fs::read_to_string(&path).map_err(|e| DataError::Io(path.display().to_string(), e))
}

/// The text of every file, for [`DataDef::from_ron`].
#[derive(Debug, Clone, Copy)]
pub struct DataSources<'a> {
    pub calendar: &'a str,
    pub grounds: &'a str,
    pub currencies: &'a str,
    pub resources: &'a str,
    pub populations: &'a str,
    pub buildings: &'a str,
    pub map: &'a str,
    /// This and the rest are from the state (see [`StateFiles`]); those above are definitions.
    pub start: &'a str,
    pub settlements: &'a str,
    pub households: &'a str,
    pub histories: &'a str,
    pub kingdoms: &'a str,
    pub roads: &'a str,
}

/// Parse a RON file. Optional fields are written as plain values (`ground: "open_land"`), not
/// `Some(...)`.
fn parse<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> Result<T, DataError> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|e| DataError::Parse(file.into(), e))
}

impl DataDef {
    /// Parse the files from their text content, and check that they fit together.
    pub fn from_ron(src: DataSources<'_>) -> Result<Self, DataError> {
        let land: MapDef = parse(MAP_FILE, src.map)?;
        let map = DataDef {
            calendar: parse(CALENDAR_FILE, src.calendar)?,
            grounds: parse(GROUNDS_FILE, src.grounds)?,
            currencies: parse(CURRENCIES_FILE, src.currencies)?,
            resources: parse(RESOURCES_FILE, src.resources)?,
            populations: parse(POPULATIONS_FILE, src.populations)?,
            buildings: parse(BUILDINGS_FILE, src.buildings)?,
            lands: land.lands,
            start: parse(START_FILE, src.start)?,
            settlements: parse(SETTLEMENTS_FILE, src.settlements)?,
            households: parse(HOUSEHOLDS_FILE, src.households)?,
            histories: parse(HISTORIES_FILE, src.histories)?,
            kingdoms: parse(KINGDOMS_FILE, src.kingdoms)?,
            roads: parse(ROADS_FILE, src.roads)?,
            rivers: land.rivers,
            mountains: land.mountains,
            forests: land.forests,
            hills: land.hills,
            marshes: land.marshes,
            fields: land.fields,
        };
        map.validate()?;
        Ok(map)
    }

    /// Load the definitions from one folder (`assets/def`) and the state from another.
    pub fn load_dirs(def: impl AsRef<Path>, state: impl AsRef<Path>) -> Result<Self, DataError> {
        Self::load_files(def, &StateFiles::read(state)?)
    }

    /// Load the definitions from a folder, and the state from files read already.
    pub fn load_files(def: impl AsRef<Path>, state: &StateFiles) -> Result<Self, DataError> {
        let read = |file: &str| read(def.as_ref(), file);
        Self::from_ron(DataSources {
            calendar: &read(CALENDAR_FILE)?,
            grounds: &read(GROUNDS_FILE)?,
            currencies: &read(CURRENCIES_FILE)?,
            resources: &read(RESOURCES_FILE)?,
            populations: &read(POPULATIONS_FILE)?,
            buildings: &read(BUILDINGS_FILE)?,
            map: &read(MAP_FILE)?,
            start: &state.start,
            settlements: &state.settlements,
            households: &state.households,
            histories: &state.histories,
            kingdoms: &state.kingdoms,
            roads: &state.roads,
        })
    }

    /// How many days it is between two settlements by road; `None` if no roads join them.
    fn days_between(&self, from: &str, to: &str) -> Option<u32> {
        // Go out from the nearest settlement each time, as far as the roads reach.
        let mut reached: BTreeMap<&str, u32> = BTreeMap::new();
        let mut ahead = BTreeSet::from([(0, from)]);
        while let Some((days, at)) = ahead.pop_first() {
            if reached.contains_key(at) {
                continue;
            }
            reached.insert(at, days);
            for r in &self.roads {
                if r.from == at {
                    ahead.insert((days + r.days, r.to.as_str()));
                } else if r.to == at {
                    ahead.insert((days + r.days, r.from.as_str()));
                }
            }
        }
        reached.get(to).copied()
    }

    /// Catch hand-editing mistakes early, reporting every problem at once.
    pub fn validate(&self) -> Result<(), DataError> {
        let mut problems = Vec::new();

        let cal = &self.calendar;
        if cal.months.is_empty() {
            problems.push("calendar has no months".to_string());
        }
        for (i, m) in cal.months.iter().enumerate() {
            if m.days == 0 {
                problems.push(format!("calendar month {} (`{}`) has 0 days", i + 1, m.name));
            }
        }
        let start = self.start.date;
        match (start.month as usize).checked_sub(1).and_then(|i| cal.months.get(i)) {
            None => problems.push(format!(
                "start month {} is not a month; they go from 1 to {}",
                start.month,
                cal.months.len()
            )),
            Some(m) if start.day == 0 || start.day > m.days => problems.push(format!(
                "start day {} is not a day of `{}`; it goes from 1 to {}",
                start.day, m.name, m.days
            )),
            Some(_) => {}
        }
        if cal.speeds.is_empty() {
            problems.push("calendar has no speeds".to_string());
        }
        if cal.speeds.contains(&0) {
            problems.push("calendar speed 0 would never move time; use pause".to_string());
        }
        if !cal.speeds.windows(2).all(|w| w[0] < w[1]) {
            problems.push(format!("calendar speeds {:?} must go from slowest to fastest, each once", cal.speeds));
        }

        // The checks on seasons below count days on the calendar, so they need a sound one.
        let calendar = Calendar { months: cal.months.clone(), speeds: cal.speeds.clone() };
        let dated = calendar.has(start.year_day());

        let mut ground_ids = HashSet::new();
        for g in &self.grounds {
            if !ground_ids.insert(g.id.as_str()) {
                problems.push(format!("duplicate ground id `{}`", g.id));
            }
        }
        let mut currency_ids = HashSet::new();
        let mut coin_values = HashSet::new();
        for c in &self.currencies {
            if !currency_ids.insert(c.id.as_str()) {
                problems.push(format!("duplicate currency id `{}`", c.id));
            }
            if !is_color(&c.color) {
                problems.push(format!("currency `{}` has color `{}`; write it as `#rrggbb`", c.id, c.color));
            }
            if c.value == 0 {
                problems.push(format!("currency `{}` has value 0; it must be above 0", c.id));
            }
            if !coin_values.insert(c.value) {
                problems.push(format!("currency `{}` has value {}, like another; each must differ", c.id, c.value));
            }
        }
        if !coin_values.contains(&1) {
            problems.push("no currency has value 1, so not every sum could be paid".to_string());
        }
        let check_coins = |problems: &mut Vec<String>, what: &str, coins: &BTreeMap<String, u64>| {
            for (currency, &n) in coins {
                if !currency_ids.contains(currency.as_str()) {
                    problems.push(format!("{what} has unknown currency `{currency}`"));
                }
                if n == 0 {
                    problems.push(format!("{what} has 0 `{currency}`; leave it out instead"));
                }
            }
        };
        let mut resource_ids = HashSet::new();
        for r in &self.resources {
            if !resource_ids.insert(r.id.as_str()) {
                problems.push(format!("duplicate resource id `{}`", r.id));
            }
            check_coins(&mut problems, &format!("resource `{}` price", r.id), &r.price);
            if !(0.0..=1.0).contains(&r.rots_a_year) {
                problems.push(format!("resource `{}` has `rots_a_year` {}; it must be between 0 and 1", r.id, r.rots_a_year));
            }
            if r.price.is_empty() {
                problems.push(format!("resource `{}` has no price; it must be above 0", r.id));
            }
        }
        let mut population_ids = HashSet::new();
        for p in &self.populations {
            if !population_ids.insert(p.id.as_str()) {
                problems.push(format!("duplicate population id `{}`", p.id));
            }
            let mut lifestyle_ids = HashSet::new();
            let mut class_sizes: Option<BTreeSet<u32>> = None;
            for l in &p.lifestyles {
                let what = format!("population `{}` lifestyle `{}`", p.id, l.id);
                if !lifestyle_ids.insert(l.id.as_str()) {
                    problems.push(format!("{what} is listed twice"));
                }
                if !is_color(&l.color) {
                    problems.push(format!("{what} has color `{}`; write it as `#rrggbb`", l.color));
                }
                if !(0.0..=2.0).contains(&l.efficiency) {
                    problems.push(format!("{what} has efficiency {}; it goes from 0 to 2", l.efficiency));
                }
                if l.households.is_empty() {
                    problems.push(format!("{what} lists no household sizes"));
                }
                let mut sizes = BTreeSet::new();
                for h in &l.households {
                    let what = format!("{what} household of {}", h.size);
                    if h.size == 0 {
                        problems.push(format!("{what}: a household has at least 1 person"));
                    }
                    if !sizes.insert(h.size) {
                        problems.push(format!("{what} is listed twice"));
                    }
                    for a in &h.needs {
                        if !resource_ids.contains(a.resource.as_str()) {
                            problems.push(format!("{what} needs unknown resource `{}`", a.resource));
                        }
                        if a.amount == 0 {
                            problems.push(format!("{what} needs 0 of `{}`; leave it out instead", a.resource));
                        }
                    }
                }
                // A household keeps its size when its lifestyle changes.
                if class_sizes.get_or_insert_with(|| sizes.clone()) != &sizes {
                    problems.push(format!("{what} lists other household sizes than the first lifestyle"));
                }
            }
            if p.lifestyles.is_empty() {
                problems.push(format!("population `{}` has no lifestyles", p.id));
            }
        }

        let mut buildings_by_id = HashMap::new();
        let check_amounts = |problems: &mut Vec<String>, what: &str, list: &[ResourceAmountDef]| {
            for a in list {
                if !resource_ids.contains(a.resource.as_str()) {
                    problems.push(format!("{what} refers to unknown resource `{}`", a.resource));
                }
                if a.amount == 0 {
                    problems.push(format!("{what} has 0 of `{}`; leave it out instead", a.resource));
                }
            }
        };
        for b in &self.buildings {
            if buildings_by_id.insert(b.id.as_str(), b).is_some() {
                problems.push(format!("duplicate building id `{}`", b.id));
            }
            match (b.is_need_ground, &b.ground, b.acres) {
                (true, Some(ground), Some(acres)) => {
                    if !ground_ids.contains(ground.as_str()) {
                        problems.push(format!("building `{}` stands on unknown ground `{ground}`", b.id));
                    }
                    if acres == 0 {
                        problems.push(format!("building `{}` takes 0 acres; it must be above 0", b.id));
                    }
                }
                (true, _, _) => problems.push(format!("building `{}` needs ground, so it must have `ground` and `acres`", b.id)),
                (false, None, None) => {}
                (false, _, _) => problems.push(format!("building `{}` needs no ground, so it must have no `ground` or `acres`", b.id)),
            }
            if b.capacity == Some(0) {
                problems.push(format!("building `{}` has capacity 0; leave it out instead", b.id));
            }
            if b.produces.is_empty() && b.capacity.is_none() && b.carts.is_none() && !b.stewards && b.port.is_none() && b.market.is_none() {
                problems.push(format!("building `{}` neither produces, stores, carts, stewards, trades nor sells anything", b.id));
            }
            if let Some(p) = b.port {
                if p.cargo_per_day == 0 {
                    problems.push(format!("building `{}` ships 0 `cargo_per_day`; it must be above 0", b.id));
                }
                if !(p.resale_at > 0.0 && p.resale_at <= p.sells_at && p.sells_at <= p.buys_at) {
                    problems.push(format!("building `{}` needs 0 < `resale_at` <= `sells_at` <= `buys_at`, or its trade would lose money or invent it", b.id));
                }
            }
            if b.reserve_days == Some(0) {
                problems.push(format!("building `{}` keeps 0 `reserve_days`; it must be above 0", b.id));
            }
            if b.reserve_days.is_some() && b.capacity.is_none() {
                problems.push(format!("building `{}` has `reserve_days`, but only a storage building (with `capacity`) keeps reserves", b.id));
            }
            if b.reserve_days.is_some() != b.unneeded_goods_share.is_some() {
                problems.push(format!("building `{}` needs both `reserve_days` and `unneeded_goods_share`, or neither", b.id));
            }
            if let Some(s) = b.unneeded_goods_share.filter(|s| !(0.0..=1.0).contains(s)) {
                problems.push(format!("building `{}` has `unneeded_goods_share` {s}; it must be from 0 to 1", b.id));
            }
            if b.carts.is_some_and(|c| c.load == 0 || c.trips_per_day == 0 || c.clear_within_days == 0 || c.hire_for_days == 0) {
                problems.push(format!("building `{}` has `carts` that move nothing; `load`, `trips_per_day`, `clear_within_days` and `hire_for_days` must be above 0", b.id));
            }
            if b.carts.is_some_and(|c| [c.home_share, c.export_share].iter().any(|s| !(0.0..=1.0).contains(s))) {
                problems.push(format!("building `{}` has `carts` with a `home_share` or `export_share` that isn't between 0 and 1", b.id));
            }
            if b.carts.is_some() && b.workers.is_empty() {
                problems.push(format!("building `{}` has `carts`, one for each worker, so it needs `workers`", b.id));
            }
            if b.market.is_some_and(|m| m.sales_per_day == 0 || m.shelves == 0) {
                problems.push(format!("building `{}` is a `market` that sells nothing; `sales_per_day` and `shelves` must be above 0", b.id));
            }
            if b.market.is_some() && !(b.produces.is_empty() && b.consumes.is_empty()) {
                problems.push(format!("building `{}` is a market, so it can't produce or consume anything", b.id));
            }
            if [b.carts.is_some(), b.stewards, b.market.is_some(), b.port.is_some()].into_iter().filter(|&is| is).count() > 1 {
                problems.push(format!("building `{}` may be only one of a carters' yard, a steward's office, a market and a port", b.id));
            }
            match (b.stewards, b.directs_carts) {
                (true, None) => problems.push(format!("building `{}` stewards, so it needs `directs_carts`", b.id)),
                (true, Some(0)) => problems.push(format!("building `{}` has 0 `directs_carts`; it must be above 0", b.id)),
                (false, Some(_)) => problems.push(format!("building `{}` has `directs_carts`, but only the steward's office directs any", b.id)),
                _ => {}
            }
            match (b.produces.is_empty(), b.per_days, b.season) {
                (true, None, None) => {}
                (true, _, _) => problems.push(format!("building `{}` produces nothing, so it must have no `per_days` or `season`", b.id)),
                (false, Some(0), None) => problems.push(format!("building `{}` has `per_days` 0; it must be above 0", b.id)),
                (false, Some(_), None) => {}
                (false, None, Some(s)) => {
                    if !calendar.has(s.sow) || !calendar.has(s.harvest) {
                        problems.push(format!("building `{}` has a `season` date that is not in the calendar", b.id));
                    } else if s.harvest_days == 0 || s.harvest_days > calendar.days_until(s.harvest, s.sow) {
                        problems.push(format!(
                            "building `{}` has `harvest_days` {}; it must be above 0 and end before the next sowing",
                            b.id, s.harvest_days
                        ));
                    }
                    if s.sow == s.harvest {
                        problems.push(format!("building `{}` sows and harvests on the same day", b.id));
                    }
                    if !b.consumes.is_empty() {
                        problems.push(format!("building `{}` has a `season`, so it can't have `consumes` (not supported yet)", b.id));
                    }
                }
                (false, _, _) => problems.push(format!("building `{}` produces, so it needs either `per_days` or a `season`", b.id)),
            }
            check_amounts(&mut problems, &format!("building `{}` `produces`", b.id), &b.produces);
            check_amounts(&mut problems, &format!("building `{}` `consumes`", b.id), &b.consumes);
            check_amounts(&mut problems, &format!("building `{}` `building_requirements`", b.id), &b.building_requirements.materials);
            if b.building_requirements.days == 0 || b.building_requirements.workers.is_empty() {
                problems.push(format!("building `{}` `building_requirements` need `days` above 0 and `workers`", b.id));
            }
            if b.building_requirements.workers.iter().any(|w| w.extra > 0) {
                problems.push(format!("building `{}` `building_requirements` can't have `extra` workers", b.id));
            }
            if b.is_buildable && (b.is_need_ground || b.season.is_some() || b.stewards) {
                problems.push(format!("building `{}` can't be `is_buildable`: not supported yet for buildings that need ground or have a season, and a kingdom has only one steward's office", b.id));
            }
            for w in b.workers.iter().chain(&b.building_requirements.workers) {
                if !population_ids.contains(w.population.as_str()) {
                    problems.push(format!("building `{}` workers refer to unknown population `{}`", b.id, w.population));
                }
                if w.count == 0 {
                    problems.push(format!("building `{}` has 0 `{}` workers; leave them out instead", b.id, w.population));
                }
                if w.extra > 0 && b.carts.is_none() {
                    problems.push(format!("building `{}` has `extra` `{}` workers, but only a carters' yard takes them on", b.id, w.population));
                }
                check_coins(&mut problems, &format!("building `{}` `{}` wage", b.id, w.population), &w.wage);
            }
        }

        let mut lands_by_id = HashMap::new();
        for land in &self.lands {
            if lands_by_id.insert(land.id.as_str(), land).is_some() {
                problems.push(format!("duplicate land id `{}`", land.id));
            }
            if land.territory.is_empty() {
                problems.push(format!("land `{}` has no territory", land.id));
            }
            for (ground, &acres) in &land.grounds {
                if !ground_ids.contains(ground.as_str()) {
                    problems.push(format!("land `{}` refers to unknown ground `{ground}`", land.id));
                }
                if acres == 0 {
                    problems.push(format!("land `{}` has 0 acres of ground `{ground}`; leave it out instead", land.id));
                }
            }
            for (i, poly) in land.territory.iter().enumerate() {
                if poly.outer.len() < 3 {
                    problems.push(format!("land `{}` polygon {i} has fewer than 3 points", land.id));
                }
            }
        }

        let highest_efficiency = self.populations.iter().flat_map(|p| &p.lifestyles).map(|l| l.efficiency).fold(1.0, f32::max);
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
            // Exactly one kind of storage building keeps a settlement's reserves, and one kind has its carts.
            let kinds_with = |has: fn(&BuildingDef) -> bool| {
                s.buildings.iter().filter(|sb| buildings_by_id.get(sb.kind.as_str()).is_some_and(|b| has(b))).count()
            };
            let keepers = kinds_with(|b| b.reserve_days.is_some());
            if keepers != 1 {
                problems.push(format!("settlement `{}` has {keepers} kinds of building with `reserve_days` (storehouses); it needs exactly one", s.id));
            }
            let yards = kinds_with(|b| b.carts.is_some());
            if yards > 1 {
                problems.push(format!("settlement `{}` has {yards} kinds of building with `carts`; it may have only one", s.id));
            }
            // A kingdom's capital has exactly one steward's office, and nowhere else has one.
            let stewards = s
                .buildings
                .iter()
                .filter(|sb| buildings_by_id.get(sb.kind.as_str()).is_some_and(|b| b.stewards))
                .count();
            let capital = self.kingdoms.iter().any(|k| k.capital == s.id);
            if capital && stewards != 1 {
                problems.push(format!("settlement `{}` is a capital, so it needs exactly one steward's office, not {stewards}", s.id));
            }
            if !capital && stewards > 0 {
                problems.push(format!("settlement `{}` has a steward's office, but only a kingdom's capital may", s.id));
            }
            // Buildings that need ground stand on the grounds of the settlement's land, and together
            // never take more acres of a ground than the land holds.
            let mut used: BTreeMap<&str, u32> = BTreeMap::new();
            let mut kinds = HashSet::new();
            for sb in &s.buildings {
                if !kinds.insert(sb.kind.as_str()) {
                    problems.push(format!("settlement `{}` lists building `{}` twice; raise its count instead", s.id, sb.kind));
                }
                if sb.count == 0 {
                    problems.push(format!("settlement `{}` has 0 `{}`; leave it out instead", s.id, sb.kind));
                }
                let Some(b) = buildings_by_id.get(sb.kind.as_str()) else {
                    problems.push(format!("settlement `{}` has unknown building `{}`", s.id, sb.kind));
                    continue;
                };
                if sb.treasury.is_some() && !b.stewards {
                    problems.push(format!("settlement `{}` `{}` has a `treasury`, but only a steward's office may", s.id, sb.kind));
                }
                if let Some(treasury) = &sb.treasury {
                    check_coins(&mut problems, &format!("settlement `{}` `{}` treasury", s.id, sb.kind), treasury);
                }
                if let Some(worked) = sb.worked_days {
                    match b.season {
                        None => problems.push(format!("settlement `{}` `{}` has `worked_days`, but only seasonal buildings may", s.id, sb.kind)),
                        Some(season) if dated && calendar.has(season.sow) && calendar.has(season.harvest) => {
                            // Days of the season so far, the start date included; none between harvest and sowing.
                            let left = calendar.days_until(start.year_day(), season.harvest);
                            let so_far = (calendar.days_until(season.sow, season.harvest) + 1).saturating_sub(left);
                            if so_far == 0 || worked > so_far {
                                problems.push(format!(
                                    "settlement `{}` `{}` has {worked} `worked_days`, but only {so_far} days have passed since sowing on the start date",
                                    s.id, sb.kind
                                ));
                            }
                        }
                        Some(_) => {}
                    }
                }
                if !sb.stockpile.is_empty() {
                    let what = format!("settlement `{}` building `{}` stockpile", s.id, sb.kind);
                    for (resource, &amount) in &sb.stockpile {
                        if !resource_ids.contains(resource.as_str()) {
                            problems.push(format!("{what} has unknown resource `{resource}`"));
                        }
                        if amount == 0 {
                            problems.push(format!("{what} has 0 of `{resource}`; leave it out instead"));
                        }
                    }
                    let stocked: u32 = sb.stockpile.values().sum();
                    match b.capacity.map(|c| c * sb.count) {
                        None => problems.push(format!("{what}: only storage buildings (with `capacity`) hold a stockpile")),
                        Some(holds) if stocked > holds => {
                            problems.push(format!("{what} has {stocked} goods, but {} of them hold only {holds}", sb.count))
                        }
                        Some(_) => {}
                    }
                }
                if !sb.shelves.is_empty() {
                    let what = format!("settlement `{}` building `{}` `shelves`", s.id, sb.kind);
                    for (resource, &amount) in &sb.shelves {
                        if !resource_ids.contains(resource.as_str()) {
                            problems.push(format!("{what} have unknown resource `{resource}`"));
                        }
                        if amount == 0 {
                            problems.push(format!("{what} have 0 of `{resource}`; leave it out instead"));
                        }
                    }
                    let stocked: u32 = sb.shelves.values().sum();
                    match b.market.map(|m| m.shelves * sb.count) {
                        None => problems.push(format!("{what}: only markets have any")),
                        Some(holds) if stocked > holds => {
                            problems.push(format!("{what} have {stocked} goods, but {} of them hold only {holds}", sb.count))
                        }
                        Some(_) => {}
                    }
                }
                if !sb.convoys.is_empty() {
                    let what = format!("settlement `{}` building `{}`", s.id, sb.kind);
                    match b.carts {
                        None => problems.push(format!("{what} has `convoys`, but only a carters' yard may")),
                        Some(c) => {
                            let carters = b.workers.iter().map(|w| w.count).sum::<u32>() * sb.count;
                            let may_leave = (carters as f32 * (1.0 - c.home_share)) as u32;
                            let away: u32 = sb.convoys.iter().map(|v| v.carts).sum();
                            if away > may_leave {
                                problems.push(format!("{what} has {away} carts in `convoys`, but only {may_leave} may leave town"));
                            }
                            for v in sb.convoys.iter().filter(|v| v.amount > scale(v.carts * c.load, highest_efficiency)) {
                                problems.push(format!("{what} convoy to `{}` has {} goods, too many for {} carts", v.to, v.amount, v.carts));
                            }
                        }
                    }
                }
                let (Some(ground), Some(acres)) = (&b.ground, b.acres) else { continue };
                if !land.grounds.contains_key(ground) {
                    problems.push(format!(
                        "settlement `{}` has `{}`, which stands on `{ground}`, but land `{}` has none",
                        s.id, sb.kind, s.land
                    ));
                    continue;
                }
                *used.entry(ground.as_str()).or_default() += acres * sb.count;
            }
            for (ground, acres) in used {
                let held = land.grounds[ground];
                if acres > held {
                    problems.push(format!(
                        "settlement `{}` buildings take {acres} acres of `{ground}`, but land `{}` holds only {held}",
                        s.id, s.land
                    ));
                }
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

        // Each household must fit its settlement and class, and where it works.
        let populations_by_id: HashMap<_, _> = self.populations.iter().map(|p| (p.id.as_str(), p)).collect();
        let workplaces = |s: &SettlementDef, kind: &str, class: &str| -> u32 {
            let places = |b: &BuildingDef| b.workers.iter().filter(|w| w.population == class).map(|w| w.count).sum::<u32>();
            s.buildings.iter().filter(|b| b.kind == kind).map(|b| buildings_by_id.get(kind).map_or(0, |k| places(k) * b.count)).sum()
        };
        let mut working: BTreeMap<(&str, &str, &str), u32> = BTreeMap::new();
        for (i, h) in self.households.iter().enumerate() {
            let what = format!("household {} (in `{}`)", i + 1, h.settlement);
            let Some(settlement) = settlements_by_id.get(h.settlement.as_str()) else {
                problems.push(format!("{what} lives in an unknown settlement"));
                continue;
            };
            match populations_by_id.get(h.class.as_str()) {
                None => {
                    problems.push(format!("{what} is of unknown population class `{}`", h.class));
                    continue;
                }
                Some(p) => match p.lifestyles.iter().find(|l| l.id == h.lifestyle) {
                    None => problems.push(format!("{what} has unknown lifestyle `{}`", h.lifestyle)),
                    Some(l) => {
                        if !l.households.iter().any(|s| s.size == h.size) {
                            problems.push(format!("{what} has size {}, which `{}` doesn't list", h.size, h.class));
                        }
                    }
                },
            }
            if let Some(job) = &h.job {
                if settlement.buildings.iter().any(|b| b.kind == *job) {
                    *working.entry((&h.settlement, job, &h.class)).or_default() += 1;
                } else {
                    problems.push(format!("{what} works in `{job}`, which its settlement doesn't have"));
                }
            }
            check_coins(&mut problems, &format!("{what} `coins`"), &h.coins);
            for (resource, &amount) in &h.inventory {
                if !resource_ids.contains(resource.as_str()) {
                    problems.push(format!("{what} owns unknown resource `{resource}`"));
                }
                if amount == 0 {
                    problems.push(format!("{what} owns 0 of `{resource}`; leave it out instead"));
                }
            }
        }
        for ((id, kind, class), count) in working {
            let places = workplaces(settlements_by_id[id], kind, class);
            if count > places {
                problems.push(format!("settlement `{id}` has {count} `{class}` households working in `{kind}`, which has work for only {places}"));
            }
        }

        let mut recorded = HashSet::new();
        for h in &self.histories {
            let what = format!("history of `{}` in `{}`", h.building, h.settlement);
            if !settlements_by_id.get(h.settlement.as_str()).is_some_and(|s| s.buildings.iter().any(|b| b.kind == h.building)) {
                problems.push(format!("{what}: there is no such building"));
                continue;
            }
            if !recorded.insert((h.settlement.as_str(), h.building.as_str())) {
                problems.push(format!("{what} is listed twice"));
            }
            if h.days.len() > calendar.year_days() as usize {
                problems.push(format!("{what} has {} days; a year has only {}", h.days.len(), calendar.year_days()));
            }
            let kind = buildings_by_id.get(h.building.as_str());
            for (i, day) in h.days.iter().enumerate() {
                let what = format!("{what}, day {}", i + 1);
                let delivered = [&day.from_kingdom, &day.from_abroad, &day.from_overseas, &day.sent];
                for resource in [&day.produced, &day.consumed, &day.rotted, &day.sold, &day.bought].into_iter().chain(delivered).flat_map(|g| g.keys()).chain(day.stock_change.keys()) {
                    if !resource_ids.contains(resource.as_str()) {
                        problems.push(format!("{what} has unknown resource `{resource}`"));
                    }
                }
                check_coins(&mut problems, &format!("{what} `earned`"), &day.earned);
                check_coins(&mut problems, &format!("{what} `spent`"), &day.spent);
                if day.moved.is_some_and(|(used, capacity)| used > capacity) {
                    problems.push(format!("{what} `moved` more goods than it could"));
                }
                if delivered.iter().any(|g| !g.is_empty()) && kind.is_some_and(|k| k.reserve_days.is_none()) {
                    problems.push(format!("{what} has goods its town received or sent, but only the building that keeps the town's reserves records them"));
                }
                if !day.stock_change.is_empty() && kind.is_some_and(|k| k.capacity.is_none()) {
                    problems.push(format!("{what} has `stock_change`, but the building stores nothing"));
                }
            }
        }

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
            if r.days == 0 {
                problems.push(format!("road `{}` takes 0 `days`; it must take at least 1", r.id()));
            }
            // Roads are two-way, so `a~b` and `b~a` are the same road.
            let pair = if r.from < r.to { (r.from.as_str(), r.to.as_str()) } else { (r.to.as_str(), r.from.as_str()) };
            if !road_pairs.insert(pair) {
                problems.push(format!("road between `{}` and `{}` is listed twice", r.from, r.to));
            }
            // Path points may be on land or at sea (routes to the islands), so no land check.
        }

        // Carts already on the road need goods, a way there, and to be still on it; those with goods to sell
        // overseas go to a port.
        for s in &self.settlements {
            for v in s.buildings.iter().flat_map(|b| &b.convoys) {
                let what = format!("settlement `{}` convoy to `{}`", s.id, v.to);
                if !resource_ids.contains(v.resource.as_str()) {
                    problems.push(format!("{what} has unknown resource `{}`", v.resource));
                }
                if v.amount == 0 || v.carts == 0 {
                    problems.push(format!("{what} has no goods or no carts; leave it out instead"));
                }
                let Some(to) = settlements_by_id.get(v.to.as_str()) else {
                    problems.push(format!("{what} goes to an unknown settlement"));
                    continue;
                };
                let has_port = to.buildings.iter().any(|b| buildings_by_id.get(b.kind.as_str()).is_some_and(|k| k.port.is_some()));
                if v.errand == ConvoyErrand::Export && !has_port {
                    problems.push(format!("{what} is an `Export`, but there is no port"));
                }
                match self.days_between(&s.id, &v.to) {
                    None => problems.push(format!("{what}: no roads go there")),
                    Some(days) => {
                        let arrives = if v.errand == ConvoyErrand::Fetch { days * 2 } else { days };
                        if v.day >= arrives {
                            problems.push(format!("{what} is on `day` {}, but its goods arrive on day {arrives}", v.day));
                        }
                    }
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
                // The mouth may reach into the sea or a lake, so the river meets the shore, and the
                // source may sit in a lake the river flows out of.
                if i > 0 && i < mouth && !on_land([x, y]) {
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

        let mut forest_ids = HashSet::new();
        for f in &self.forests {
            if !forest_ids.insert(f.id.as_str()) {
                problems.push(format!("duplicate forest id `{}`", f.id));
            }
            if f.trees.is_empty() {
                problems.push(format!("forest `{}` has no trees", f.id));
            }
            for (i, &[x, y, size]) in f.trees.iter().enumerate() {
                if !(size > 0.0) {
                    problems.push(format!("forest `{}` tree {i} has size {size}; it must be above 0", f.id));
                }
                if !on_land([x, y]) {
                    problems.push(format!("forest `{}` tree {i} ({x}, {y}) is not on land", f.id));
                }
            }
        }

        for (i, h) in self.hills.iter().enumerate() {
            if !(h.width > 0.0 && h.height > 0.0) {
                problems.push(format!("hill {i} at {:?} has width {} and height {}; both must be above 0", h.position, h.width, h.height));
            }
            if !on_land(h.position) {
                problems.push(format!("hill {i} at {:?} is not on land", h.position));
            }
        }

        // Patches of small marks (reeds, plots): unique ids, each mark on land with a size.
        let mut check_marks = |what: &str, ids: &mut HashSet<String>, id: &str, marks: Vec<(Point, f32)>| {
            if !ids.insert(id.to_string()) {
                problems.push(format!("duplicate {what} id `{id}`"));
            }
            if marks.is_empty() {
                problems.push(format!("{what} `{id}` is empty"));
            }
            for (i, (p, size)) in marks.into_iter().enumerate() {
                if !(size > 0.0) {
                    problems.push(format!("{what} `{id}` mark {i} has size {size}; it must be above 0"));
                }
                if !on_land(p) {
                    problems.push(format!("{what} `{id}` mark {i} {p:?} is not on land"));
                }
            }
        };
        let mut ids = HashSet::new();
        for m in &self.marshes {
            check_marks("marsh", &mut ids, &m.id, m.reeds.iter().map(|&[x, y, s]| ([x, y], s)).collect());
        }
        let mut ids = HashSet::new();
        for f in &self.fields {
            check_marks("field", &mut ids, &f.id, f.plots.iter().map(|&[x, y, w, h, _]| ([x, y], w.min(h))).collect());
        }

        if problems.is_empty() { Ok(()) } else { Err(DataError::Invalid(problems)) }
    }

    /// Insert the calendar, the start date and the clock (slowest speed, paused) as resources, and
    /// spawn one entity per ground, currency, resource, population class, lifestyle, building kind, land, settlement, household, building, kingdom, road, convoy, river, mountain, hill, forest,
    /// marsh and field patch.
    pub fn spawn(&self, world: &mut World) {
        world.insert_resource(Calendar { months: self.calendar.months.clone(), speeds: self.calendar.speeds.clone() });
        world.insert_resource(self.start.date);
        world.insert_resource(GameClock { speed: self.calendar.speeds[0], paused: true });
        let ground_entities: Vec<_> = self
            .grounds
            .iter()
            .map(|g| (g.id.as_str(), world.spawn((GroundId(g.id.clone()), GroundName(g.name.clone()))).id()))
            .collect();
        let ground_entity: HashMap<_, _> = ground_entities.iter().copied().collect();
        let currency_entity: HashMap<_, _> = self
            .currencies
            .iter()
            .map(|c| (c.id.as_str(), world.spawn((CurrencyId(c.id.clone()), CurrencyName(c.name.clone()), CurrencyColor(c.color.clone()), CurrencyValue(c.value))).id()))
            .collect();
        let coins = |of: &BTreeMap<String, u64>| -> Coins { of.iter().map(|(id, &n)| (currency_entity[id.as_str()], n)).collect() };
        // The most valuable coin first.
        let mut currencies: Vec<(Entity, u64)> = self.currencies.iter().map(|c| (currency_entity[c.id.as_str()], c.value)).collect();
        currencies.sort_by(|a, b| b.1.cmp(&a.1));
        let coinage = Coinage { currencies };
        world.insert_resource(coinage.clone());
        let resource_entity: HashMap<_, _> = self
            .resources
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let mut resource =
                    world.spawn((ResourceId(r.id.clone()), ResourceName(r.name.clone()), ResourceOrder(i), ResourcePrice(coinage.worth(&coins(&r.price)))));
                if r.rots_a_year > 0.0 {
                    resource.insert(ResourceRot(r.rots_a_year));
                }
                (r.id.as_str(), resource.id())
            })
            .collect();
        let amounts = |list: &[ResourceAmountDef]| -> Vec<ResourceAmount> {
            list.iter().map(|a| ResourceAmount { resource: resource_entity[a.resource.as_str()], amount: a.amount }).collect()
        };
        let mut population_entity = HashMap::new();
        let mut lifestyle_entity = HashMap::new();
        for p in &self.populations {
            for l in &p.lifestyles {
                let mut sizes: Vec<SizeNeeds> =
                    l.households.iter().map(|h| SizeNeeds { size: h.size, needs: amounts(&h.needs) }).collect();
                sizes.sort_by_key(|s| s.size);
                let lifestyle = world
                    .spawn((
                        LifestyleId(l.id.clone()),
                        LifestyleName(l.name.clone()),
                        LifestyleColor(l.color.clone()),
                        LifestyleEfficiency(l.efficiency),
                        LifestyleNeeds(sizes),
                    ))
                    .id();
                lifestyle_entity.insert((p.id.as_str(), l.id.as_str()), (lifestyle, l.efficiency));
            }
            // The most efficient lifestyle first.
            let mut ways: Vec<(Entity, f32)> = p.lifestyles.iter().map(|l| lifestyle_entity[&(p.id.as_str(), l.id.as_str())]).collect();
            ways.sort_by(|a, b| b.1.total_cmp(&a.1));
            let population = world
                .spawn((
                    PopulationId(p.id.clone()),
                    PopulationName(p.name.clone()),
                    PopulationLifestyles(ways.into_iter().map(|(l, _)| l).collect()),
                ))
                .id();
            population_entity.insert(p.id.as_str(), population);
        }
        let groups = |list: &[WorkersDef]| -> Vec<WorkerGroup> {
            let of = |w: &WorkersDef| WorkerGroup { population: population_entity[w.population.as_str()], count: w.count, extra: w.extra, wage: coinage.worth(&coins(&w.wage)) };
            list.iter().map(of).collect()
        };
        let highest = lifestyle_entity.values().map(|(_, e)| *e).fold(1.0, f32::max);
        let mut building_kind_entity = HashMap::new();
        for b in &self.buildings {
            let mut kind = world.spawn((
                BuildingKindId(b.id.clone()),
                BuildingKindName(b.name.clone()),
                BuildingKindDescription(b.description.clone()),
                BuildingKindConstruction {
                    days: b.building_requirements.days,
                    workers: groups(&b.building_requirements.workers),
                    materials: amounts(&b.building_requirements.materials),
                },
            ));
            if let (Some(ground), Some(acres)) = (&b.ground, b.acres) {
                kind.insert((BuildingKindGround(ground_entity[ground.as_str()]), BuildingKindAcres(acres)));
            }
            if !b.produces.is_empty() {
                kind.insert(BuildingKindProduces(amounts(&b.produces)));
            }
            if let Some(days) = b.per_days {
                kind.insert(BuildingKindPerDays(days));
            }
            if let Some(s) = b.season {
                kind.insert(BuildingKindSeason { sow: s.sow, harvest: s.harvest, harvest_days: s.harvest_days });
            }
            if !b.consumes.is_empty() {
                kind.insert(BuildingKindConsumes(amounts(&b.consumes)));
            }
            // Internal storage holds exactly one batch or harvest, made as efficiently as any lifestyle
            // allows, and a day of what it consumes.
            let mut storage: Vec<ResourceAmount> = Vec::new();
            let output = amounts(&b.produces).into_iter().map(|a| ResourceAmount { amount: scale(a.amount, highest), ..a });
            for a in output.chain(amounts(&b.consumes)) {
                match storage.iter_mut().find(|s| s.resource == a.resource) {
                    Some(s) => s.amount += a.amount,
                    None => storage.push(a),
                }
            }
            if !storage.is_empty() {
                kind.insert(BuildingKindInternalStorage(storage));
            }
            if let (Some(days), Some(share)) = (b.reserve_days, b.unneeded_goods_share) {
                kind.insert((BuildingKindReserveDays(days), BuildingKindUnneededGoodsShare(share)));
            }
            if let Some(c) = b.carts {
                kind.insert(BuildingKindCarts { load: c.load, trips_per_day: c.trips_per_day, clear_within_days: c.clear_within_days, hire_for_days: c.hire_for_days, home_share: c.home_share, export_share: c.export_share });
            }
            if let Some(carts) = b.directs_carts {
                kind.insert(BuildingKindLogistics(carts));
            }
            if let Some(m) = b.market {
                kind.insert((BuildingKindMarketplace { shelves: m.shelves }, BuildingKindLogistics(m.sales_per_day)));
            }
            if b.stewards {
                kind.insert(BuildingKindStewardship);
            }
            if let Some(p) = b.port {
                kind.insert(BuildingKindPort {
                    cargo_per_day: p.cargo_per_day,
                    sells_at: p.sells_at,
                    buys_at: p.buys_at,
                    resale_at: p.resale_at,
                });
            }
            if !b.workers.is_empty() {
                kind.insert(BuildingKindWorkers(groups(&b.workers)));
            }
            if b.is_buildable {
                kind.insert(BuildingKindBuildable);
            }
            if let Some(capacity) = b.capacity {
                kind.insert(BuildingKindCapacity(capacity));
            }
            building_kind_entity.insert(b.id.as_str(), kind.id());
        }
        let mut land_entities = HashMap::new();
        for land in &self.lands {
            // In `grounds.ron` order, so every land lists its grounds the same way round.
            let grounds = ground_entities
                .iter()
                .filter_map(|&(id, ground)| land.grounds.get(id).map(|&acres| LandGround { ground, acres }))
                .collect();
            let entity = world
                .spawn((
                    LandId(land.id.clone()),
                    LandName(land.name.clone()),
                    LandTerritory(land.territory.clone()),
                    LandGrounds(grounds),
                ))
                .id();
            land_entities.insert(land.id.as_str(), entity);
        }
        let amounts_by_id = |of: &BTreeMap<String, u32>| -> BTreeMap<Entity, u32> {
            of.iter().map(|(id, &n)| (resource_entity[id.as_str()], n)).collect()
        };
        let mut settlement_entities = HashMap::new();
        let mut building_entities = HashMap::new();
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
            for b in &s.buildings {
                let mut building = world.spawn((
                    BuildingSettlement(entity),
                    BuildingOfKind(building_kind_entity[b.kind.as_str()]),
                    BuildingCount(b.count),
                    BuildingStaff::default(),
                ));
                building_entities.insert((s.id.as_str(), b.kind.as_str()), building.id());
                let kind = self.buildings.iter().find(|k| k.id == b.kind);
                // A town's demands and reserves are worked out each day, by the building that keeps them.
                if kind.is_some_and(|k| k.reserve_days.is_some()) {
                    building.insert((BuildingNeeds::default(), BuildingExpected::default(), BuildingDemands::default(), BuildingReserves::default(), BuildingProvisions::default(), BuildingDeliveries::default()));
                }
                // The steward's office holds the kingdom's money; it and the ports list what is for trade.
                if kind.is_some_and(|k| k.stewards) {
                    building.insert((BuildingTreasury(b.treasury.as_ref().map(&coins).unwrap_or_default()), BuildingMarket::default()));
                }
                if kind.is_some_and(|k| k.port.is_some()) {
                    building.insert(BuildingMarket::default());
                }
                // How many goods the carts can move, the steward can trade and the market can sell is renewed
                // each day.
                if kind.is_some_and(|k| k.carts.is_some() || k.directs_carts.is_some() || k.market.is_some()) {
                    building.insert(BuildingLogistics::default());
                }
                if kind.is_some_and(|k| k.carts.is_some()) {
                    building.insert((BuildingErrands::default(), BuildingExtraJobs::default(), BuildingCartsAway::default()));
                }
                // How efficient the workers are is worked out each day, where it makes a difference.
                if kind.is_some_and(|k| {
                    !k.produces.is_empty() || k.capacity.is_some() || k.carts.is_some() || k.directs_carts.is_some() || k.market.is_some() || k.port.is_some()
                }) {
                    building.insert(BuildingEfficiency(1.0));
                }
                // Batches are already under way; a crop is as far along as its `worked_days` say.
                if let Some(per_days) = kind.and_then(|k| k.per_days) {
                    building.insert(BuildingCycle::running(per_days));
                }
                if kind.is_some_and(|k| k.season.is_some()) {
                    building.insert(b.worked_days.map_or(BuildingCrop::Resting, |days| BuildingCrop::Growing { worked: days as f32 }));
                }
                // Nothing is short before the first day.
                if kind.is_some_and(|k| !k.consumes.is_empty()) {
                    building.insert(BuildingSupplied(1.0));
                }
                // Internal storage starts empty; a market has its `shelves`.
                if kind.is_some_and(|k| !k.produces.is_empty() || !k.consumes.is_empty() || k.market.is_some()) {
                    building.insert(BuildingInternalStorage(amounts_by_id(&b.shelves)));
                }
                // Storage buildings hold goods, starting from their `stockpile`.
                let stockpile = amounts_by_id(&b.stockpile);
                if kind.is_some_and(|k| k.capacity.is_some()) {
                    building.insert((BuildingStockpile(stockpile.clone()), BuildingRot::default()));
                }
                // What it did before the game starts.
                let days = self
                    .histories
                    .iter()
                    .filter(|h| h.settlement == s.id && h.building == b.kind)
                    .flat_map(|h| &h.days)
                    .map(|d| BuildingDay {
                        produced: amounts_by_id(&d.produced),
                        consumed: amounts_by_id(&d.consumed),
                        rotted: amounts_by_id(&d.rotted),
                        sold: amounts_by_id(&d.sold),
                        bought: amounts_by_id(&d.bought),
                        earned: coinage.worth(&coins(&d.earned)),
                        spent: coinage.worth(&coins(&d.spent)),
                        moved: d.moved.map(|(used, capacity)| BuildingLogistics { used, capacity }).unwrap_or_default(),
                        efficiency: d.efficiency,
                        stock_change: d.stock_change.iter().map(|(id, &n)| (resource_entity[id.as_str()], n)).collect(),
                        deliveries: BuildingDeliveries {
                            kingdom: amounts_by_id(&d.from_kingdom),
                            abroad: amounts_by_id(&d.from_abroad),
                            overseas: amounts_by_id(&d.from_overseas),
                            sent: amounts_by_id(&d.sent),
                        },
                    })
                    .collect();
                building.insert(BuildingHistory { days, held: stockpile });
            }
        }
        for h in &self.households {
            let (lifestyle, efficiency) = lifestyle_entity[&(h.class.as_str(), h.lifestyle.as_str())];
            let mut household = world.spawn((
                HouseholdSettlement(settlement_entities[h.settlement.as_str()]),
                HouseholdClass(population_entity[h.class.as_str()]),
                HouseholdLifestyle(lifestyle),
                HouseholdSize(h.size),
                HouseholdInventory(h.inventory.iter().map(|(id, &n)| (resource_entity[id.as_str()], n)).collect()),
                HouseholdCoins(coins(&h.coins)),
                HouseholdFed(1.0),
                HouseholdEfficiency(efficiency),
            ));
            if let Some(job) = &h.job {
                household.insert(HouseholdJob(building_entities[&(h.settlement.as_str(), job.as_str())]));
            }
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
                RoadDays(r.days),
                RoadEnds([settlement_entities[r.from.as_str()], settlement_entities[r.to.as_str()]]),
                RoadPath(line),
            ));
        }

        // With the roads there, the ways between towns are known, and the carts on them can be placed.
        let routes = Routes::find(world);
        let mut sent = ConvoysSent::default();
        for s in &self.settlements {
            for (b, v) in s.buildings.iter().flat_map(|b| b.convoys.iter().map(move |v| (b, v))) {
                let (home, to) = (settlement_entities[s.id.as_str()], settlement_entities[v.to.as_str()]);
                let Some(days) = routes.between(home, to).map(|r| r.days) else { continue };
                let yard = building_entities[&(s.id.as_str(), b.kind.as_str())];
                let kingdom = |settlement: Entity| world.get::<SettlementKingdom>(settlement).map(|k| k.0);
                let origin = match v.errand {
                    ConvoyErrand::Export => Origin::Overseas,
                    _ if kingdom(home) == kingdom(to) => Origin::Kingdom,
                    _ => Origin::Abroad,
                };
                if let Some(mut away) = world.get_mut::<BuildingCartsAway>(yard) {
                    away.total += v.carts;
                    if v.errand == ConvoyErrand::Export {
                        away.exporting += v.carts;
                    }
                }
                sent.0 += 1;
                world.spawn((
                    ConvoyId(sent.0),
                    ConvoyYard(yard),
                    ConvoyCarts(v.carts),
                    v.errand,
                    ConvoyRoute { home, to, days },
                    ConvoyDay(v.day),
                    ConvoyCargo { resource: resource_entity[v.resource.as_str()], amount: v.amount, origin },
                ));
            }
        }
        world.insert_resource(routes);
        world.insert_resource(sent);
        for r in &self.rivers {
            world.spawn((RiverId(r.id.clone()), RiverName(r.name.clone()), RiverPath(r.path.clone())));
        }
        for m in &self.mountains {
            world.spawn((MountainPosition(m.position), MountainSize { width: m.width, height: m.height }));
        }
        for f in &self.forests {
            world.spawn((ForestId(f.id.clone()), ForestName(f.name.clone()), f.kind, ForestTrees(f.trees.clone())));
        }
        for h in &self.hills {
            world.spawn((HillPosition(h.position), HillSize { width: h.width, height: h.height }));
        }
        for m in &self.marshes {
            world.spawn((MarshId(m.id.clone()), MarshReeds(m.reeds.clone())));
        }
        for f in &self.fields {
            world.spawn((FieldId(f.id.clone()), FieldPlots(f.plots.clone())));
        }
    }
}

/// Whether it is a colour written as `#rrggbb`.
fn is_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()))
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
