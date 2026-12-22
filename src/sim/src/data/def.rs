use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::path::Path;

use bevy_ecs::prelude::*;
use serde::Deserialize;

use super::HouseholdsDef;
use crate::components::*;
use crate::resources::{Calendar, CalendarMonth, Coinage, GameClock, GameDate, YearDay};

pub const MAP_FILE: &str = "map.ron";
pub const SETTLEMENTS_FILE: &str = "settlements.ron";
pub const HOUSEHOLDS_FILE: &str = "households.ron";
pub const KINGDOMS_FILE: &str = "kingdoms.ron";
pub const START_FILE: &str = "start.ron";
pub const ROADS_FILE: &str = "roads.ron";
pub const AGREEMENTS_FILE: &str = "agreements.ron";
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
    pub households: HouseholdsDef,
    pub kingdoms: Vec<KingdomDef>,
    pub roads: Vec<RoadDef>,
    pub agreements: Vec<AgreementDef>,
    pub rivers: Vec<RiverDef>,
    pub mountains: Vec<MountainDef>,
    pub forests: Vec<ForestDef>,
    pub hills: Vec<HillDef>,
    pub marshes: Vec<MarshDef>,
    pub fields: Vec<FieldDef>,
}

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

#[derive(Debug, Clone, Deserialize)]
pub struct CalendarDef {
    pub speeds: Vec<u32>,
    pub months: Vec<CalendarMonth>,
}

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
    pub color: String,
    pub value: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResourceDef {
    pub id: String,
    pub name: String,
    pub price: BTreeMap<String, u64>,
    #[serde(default)]
    pub rots_a_year: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub enum TradeLinkDef {
    Town(String),
    Port(String),
}

impl TradeLinkDef {
    fn town(&self) -> &str {
        match self {
            TradeLinkDef::Town(t) | TradeLinkDef::Port(t) => t,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub enum LocalUseDef {
    Households,
    Building(String),
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum StockKeepDef {
    Days(u32),
    Amount(u32),
}

#[derive(Debug, Clone, Deserialize)]
pub struct StockBlockDef {
    pub keep: StockKeepDef,
    #[serde(default)]
    pub imports: Vec<TradeLinkDef>,
    #[serde(default)]
    pub exports: Vec<TradeLinkDef>,
    #[serde(default)]
    pub uses: Vec<LocalUseDef>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct StockPlanDef {
    #[serde(default)]
    pub blocks: Vec<StockBlockDef>,
    #[serde(default)]
    pub shared: Vec<TradeLinkDef>,
    #[serde(default)]
    pub shared_uses: Vec<LocalUseDef>,
}

pub type StockDef = BTreeMap<String, StockPlanDef>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum AgreementKindDef {
    Town,
    PortSale,
    PortPurchase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum AgreementModeDef {
    Auto { refill: u32, hold: u32 },
    Fixed(u32),
}

#[derive(Debug, Clone, Deserialize)]
pub struct AgreementDef {
    pub resource: String,
    pub kind: AgreementKindDef,
    pub from: String,
    pub to: String,
    pub mode: AgreementModeDef,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PopulationDef {
    pub id: String,
    pub name: String,
    pub decline_days: u32,
    pub recovery_days: u32,
    pub migration: MigrationDef,
    pub lifestyles: Vec<LifestyleDef>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct MigrationDef {
    pub jobless_days: u32,
    pub unhappy_below: f32,
    pub happier_by: f32,
    pub leaving_share: u32,
    pub foreign: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LifestyleDef {
    pub id: String,
    pub name: String,
    pub color: String,
    pub happiness: f32,
    pub households: Vec<HouseholdNeedsDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HouseholdNeedsDef {
    pub size: u32,
    pub needs: Vec<ResourceAmountDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WorkersDef {
    pub population: String,
    pub count: u32,
    pub wage: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResourceAmountDef {
    pub resource: String,
    pub amount: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BuildingDef {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub kind: BuildingType,
    #[serde(default)]
    pub ground: Option<String>,
    #[serde(default)]
    pub acres: Option<u32>,
    #[serde(default)]
    pub capacity: Option<u32>,
    #[serde(default)]
    pub overflow_loss_a_day: Option<f32>,
    #[serde(default)]
    pub market: Option<MarketDef>,
    #[serde(default)]
    pub wagons: Option<WagonsDef>,
    #[serde(default)]
    pub port: Option<PortDef>,
    #[serde(default)]
    pub produces: Vec<ResourceAmountDef>,
    #[serde(default)]
    pub per_days: Option<u32>,
    #[serde(default)]
    pub season: Option<SeasonDef>,
    #[serde(default)]
    pub consumes: Vec<ResourceAmountDef>,
    #[serde(default)]
    pub workers: Vec<WorkersDef>,
    #[serde(default)]
    pub sub_buildings: Vec<BuildingDef>,
    #[serde(skip)]
    pub parent: Option<String>,
}

impl BuildingDef {
    fn sub_type(&self) -> Option<BuildingType> {
        match self.kind {
            BuildingType::Management => Some(BuildingType::Production),
            BuildingType::Market | BuildingType::Port | BuildingType::Transport | BuildingType::Storage => Some(self.kind),
            _ => None,
        }
    }

    fn flatten(list: Vec<Self>) -> Vec<Self> {
        let mut flat = Vec::new();
        for mut b in list {
            let subs = std::mem::take(&mut b.sub_buildings);
            let id = b.id.clone();
            flat.push(b);
            for mut sub in Self::flatten(subs) {
                sub.parent.get_or_insert_with(|| id.clone());
                flat.push(sub);
            }
        }
        flat
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct WagonsDef {
    pub count: u32,
    pub capacity: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct MarketDef {
    pub sales_per_day: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PortDef {
    pub cargo_per_day: u32,
    pub buys_at: f32,
    pub sells_at: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SeasonDef {
    pub sow: YearDay,
    pub harvest: YearDay,
    pub harvest_days: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LandDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub grounds: BTreeMap<String, u32>,
    pub territory: Vec<Polygon>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettlementDef {
    pub id: String,
    pub name: String,
    pub land: String,
    pub position: Point,
    #[serde(default)]
    pub buildings: Vec<SettlementBuildingDef>,
}

impl SettlementDef {
    fn stock(&self) -> Option<&StockDef> {
        self.buildings.iter().map(|b| &b.stock).find(|r| !r.is_empty())
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettlementBuildingDef {
    pub kind: String,
    #[serde(default = "one")]
    pub count: u32,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub worked_days: Option<u32>,
    #[serde(default)]
    pub treasury: Option<BTreeMap<String, u64>>,
    #[serde(default)]
    pub stockpile: BTreeMap<String, u32>,
    #[serde(default)]
    pub sub_buildings: Vec<SettlementBuildingDef>,
    #[serde(default)]
    pub stock: StockDef,
    #[serde(skip)]
    pub parent: Option<String>,
}

impl SettlementBuildingDef {
    fn flatten(list: Vec<Self>) -> Vec<Self> {
        let mut flat = Vec::new();
        for mut b in list {
            let subs = std::mem::take(&mut b.sub_buildings);
            let kind = b.kind.clone();
            flat.push(b);
            for mut sub in Self::flatten(subs) {
                sub.parent.get_or_insert_with(|| kind.clone());
                flat.push(sub);
            }
        }
        flat
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct KingdomDef {
    pub id: String,
    pub name: String,
    pub capital: String,
    pub lands: Vec<String>,
    #[serde(default)]
    pub pacts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RoadDef {
    pub from: String,
    pub to: String,
    pub days: u32,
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
    pub path: Vec<RiverPoint>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MountainDef {
    pub position: Point,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ForestDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: ForestKind,
    pub trees: Vec<ForestTree>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HillDef {
    pub position: Point,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarshDef {
    pub id: String,
    pub reeds: Vec<MarshReed>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FieldDef {
    pub id: String,
    pub plots: Vec<FieldPlot>,
}

fn one() -> u32 {
    1
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone)]
pub struct StateFiles {
    pub start: String,
    pub settlements: String,
    pub households: String,
    pub kingdoms: String,
    pub roads: String,
    pub agreements: String,
}

impl StateFiles {
    pub fn read(dir: impl AsRef<Path>) -> Result<Self, DataError> {
        let read = |file: &str| read(dir.as_ref(), file);
        Ok(StateFiles {
            start: read(START_FILE)?,
            settlements: read(SETTLEMENTS_FILE)?,
            households: read(HOUSEHOLDS_FILE)?,
            kingdoms: read(KINGDOMS_FILE)?,
            roads: read(ROADS_FILE)?,
            agreements: read(AGREEMENTS_FILE)?,
        })
    }
}

fn read(dir: &Path, file: &str) -> Result<String, DataError> {
    let path = dir.join(file);
    std::fs::read_to_string(&path).map_err(|e| DataError::Io(path.display().to_string(), e))
}

#[derive(Debug, Clone, Copy)]
pub struct DataSources<'a> {
    pub calendar: &'a str,
    pub grounds: &'a str,
    pub currencies: &'a str,
    pub resources: &'a str,
    pub populations: &'a str,
    pub buildings: &'a str,
    pub map: &'a str,
    pub start: &'a str,
    pub settlements: &'a str,
    pub households: &'a str,
    pub kingdoms: &'a str,
    pub roads: &'a str,
    pub agreements: &'a str,
}

fn parse<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> Result<T, DataError> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|e| DataError::Parse(file.into(), e))
}

impl DataDef {
    pub fn from_ron(src: DataSources<'_>) -> Result<Self, DataError> {
        let land: MapDef = parse(MAP_FILE, src.map)?;
        let mut settlements: Vec<SettlementDef> = parse(SETTLEMENTS_FILE, src.settlements)?;
        for s in &mut settlements {
            s.buildings = SettlementBuildingDef::flatten(std::mem::take(&mut s.buildings));
        }
        let map = DataDef {
            calendar: parse(CALENDAR_FILE, src.calendar)?,
            grounds: parse(GROUNDS_FILE, src.grounds)?,
            currencies: parse(CURRENCIES_FILE, src.currencies)?,
            resources: parse(RESOURCES_FILE, src.resources)?,
            populations: parse(POPULATIONS_FILE, src.populations)?,
            buildings: BuildingDef::flatten(parse(BUILDINGS_FILE, src.buildings)?),
            lands: land.lands,
            start: parse(START_FILE, src.start)?,
            settlements,
            households: parse(HOUSEHOLDS_FILE, src.households)?,
            kingdoms: parse(KINGDOMS_FILE, src.kingdoms)?,
            roads: parse(ROADS_FILE, src.roads)?,
            agreements: parse(AGREEMENTS_FILE, src.agreements)?,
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

    pub fn load_dirs(def: impl AsRef<Path>, state: impl AsRef<Path>) -> Result<Self, DataError> {
        Self::load_files(def, &StateFiles::read(state)?)
    }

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
            kingdoms: &state.kingdoms,
            roads: &state.roads,
            agreements: &state.agreements,
        })
    }

    fn wanted_agreements(&self) -> BTreeSet<(AgreementKindDef, String, String, String)> {
        let plan_of = |town: &str, resource: &str| self.settlements.iter().find(|s| s.id == town).and_then(|s| s.stock()).and_then(|st| st.get(resource));
        let gives_to = |giver: &str, taker: &str, resource: &str| {
            plan_of(giver, resource).is_some_and(|p| {
                p.blocks.iter().flat_map(|b| b.exports.iter()).chain(p.shared.iter()).any(|l| matches!(l, TradeLinkDef::Town(t) if t == taker))
            })
        };
        let mut wanted = BTreeSet::new();
        for s in &self.settlements {
            for (resource, plan) in s.stock().into_iter().flatten() {
                for link in plan.blocks.iter().flat_map(|b| b.imports.iter()) {
                    match link {
                        TradeLinkDef::Town(giver) if gives_to(giver, &s.id, resource) => {
                            wanted.insert((AgreementKindDef::Town, giver.clone(), s.id.clone(), resource.clone()));
                        }
                        TradeLinkDef::Port(at) if *at != s.id => {
                            wanted.insert((AgreementKindDef::PortPurchase, at.clone(), s.id.clone(), resource.clone()));
                        }
                        _ => {}
                    }
                }
                for link in plan.blocks.iter().flat_map(|b| b.exports.iter()).chain(plan.shared.iter()) {
                    if let TradeLinkDef::Port(at) = link
                        && *at != s.id
                    {
                        wanted.insert((AgreementKindDef::PortSale, s.id.clone(), at.clone(), resource.clone()));
                    }
                }
            }
        }
        wanted
    }

    fn check_agreements(&self, problems: &mut Vec<String>, resource_ids: &HashSet<&str>, settlements_by_id: &HashMap<&str, &SettlementDef>) {
        let wanted = self.wanted_agreements();
        let mut seen = BTreeSet::new();
        for a in &self.agreements {
            let what = format!("agreement {:?} `{}` from `{}` to `{}`", a.kind, a.resource, a.from, a.to);
            if !resource_ids.contains(a.resource.as_str()) {
                problems.push(format!("{what} is for an unknown resource"));
            }
            for end in [&a.from, &a.to] {
                if !settlements_by_id.contains_key(end.as_str()) {
                    problems.push(format!("{what} refers to unknown settlement `{end}`"));
                }
            }
            let key = (a.kind, a.from.clone(), a.to.clone(), a.resource.clone());
            if !seen.insert(key.clone()) {
                problems.push(format!("{what} is listed twice"));
            }
            if !wanted.contains(&key) {
                problems.push(format!("{what} has no matching trade links in the towns' stock plans"));
            }
            match a.mode {
                AgreementModeDef::Auto { refill, hold } if !REFILL_SPEEDS.contains(&refill) || !HOLD_LEVELS.contains(&hold) => {
                    problems.push(format!("{what} has `Auto` with a `refill` not in {REFILL_SPEEDS:?} or a `hold` not in {HOLD_LEVELS:?}"))
                }
                AgreementModeDef::Fixed(0) => problems.push(format!("{what} is `Fixed` at 0 a day")),
                _ => {}
            }
        }
        for (kind, from, to, resource) in wanted.iter().filter(|k| !seen.contains(*k)) {
            problems.push(format!("the trade of `{resource}` from `{from}` to `{to}` ({kind:?}) needs an entry in {AGREEMENTS_FILE}"));
        }
        for s in &self.settlements {
            let yards = s.buildings.iter().filter(|sb| self.buildings.iter().any(|b| b.id == sb.kind && b.wagons.is_some())).count();
            if yards > 1 {
                problems.push(format!("settlement `{}` has more than one wagons building", s.id));
            }
        }
    }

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
                if !(0.0..=2.0).contains(&l.happiness) {
                    problems.push(format!("{what} has happiness {}; it goes from 0 to 2", l.happiness));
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
                if class_sizes.get_or_insert_with(|| sizes.clone()) != &sizes {
                    problems.push(format!("{what} lists other household sizes than the first lifestyle"));
                }
            }
            if p.lifestyles.is_empty() {
                problems.push(format!("population `{}` has no lifestyles", p.id));
            }
            if p.decline_days == 0 || p.recovery_days == 0 {
                problems.push(format!("population `{}` has 0 `decline_days` or `recovery_days`; at least 1", p.id));
            }
            let m = &p.migration;
            if m.jobless_days == 0 {
                problems.push(format!("population `{}` migration has 0 `jobless_days`; at least 1", p.id));
            }
            if !(0.0..=2.0).contains(&m.unhappy_below) || !(0.0..=2.0).contains(&m.happier_by) {
                problems.push(format!("population `{}` migration needs `unhappy_below` and `happier_by` from 0 to 2", p.id));
            }
            if !(1..=100).contains(&m.leaving_share) || m.foreign > 100 {
                problems.push(format!("population `{}` migration needs `leaving_share` from 1 to 100 and `foreign` up to 100 (percent)", p.id));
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
            match (&b.ground, b.acres) {
                (Some(ground), Some(acres)) => {
                    if !ground_ids.contains(ground.as_str()) {
                        problems.push(format!("building `{}` stands on unknown ground `{ground}`", b.id));
                    }
                    if acres == 0 {
                        problems.push(format!("building `{}` takes 0 acres; it must be above 0", b.id));
                    }
                    if b.kind != BuildingType::Production {
                        problems.push(format!("building `{}` stands on ground, but only a `Production` building may", b.id));
                    }
                }
                (None, None) => {}
                _ => problems.push(format!("building `{}` needs both `ground` and `acres`, or neither", b.id)),
            }
            let fields = [
                (b.market.is_some(), BuildingType::Market, "market"),
                (b.port.is_some(), BuildingType::Port, "port"),
                (b.wagons.is_some(), BuildingType::Transport, "wagons"),
                (b.capacity.is_some(), BuildingType::Storage, "capacity"),
                (!b.produces.is_empty(), BuildingType::Production, "produces"),
            ];
            let subs: Vec<_> = self.buildings.iter().filter(|sub| sub.parent.as_deref() == Some(b.id.as_str())).collect();
            if subs.is_empty() {
                if b.kind == BuildingType::Management {
                    problems.push(format!("building `{}` is a `Management` building, so it needs `sub_buildings`", b.id));
                }
                for (has, kind, field) in fields {
                    if has && b.kind != kind {
                        problems.push(format!("building `{}` has `{field}`, but only a `{kind:?}` building may", b.id));
                    }
                    if !has && b.kind == kind {
                        problems.push(format!("building `{}` is a `{kind:?}` building, so it needs `{field}`", b.id));
                    }
                }
            } else {
                for (_, _, field) in fields.into_iter().filter(|(has, ..)| *has) {
                    problems.push(format!("building `{}` has `sub_buildings`, so its `{field}` goes on them", b.id));
                }
                match b.sub_type() {
                    None => problems.push(format!("building `{}` is a `{:?}` building, which can't have `sub_buildings`", b.id, b.kind)),
                    Some(kind) => {
                        for sub in subs.iter().filter(|sub| sub.kind != kind) {
                            problems.push(format!("building `{}` is a sub-building of `{}`, so it must be a `{kind:?}` building", sub.id, b.id));
                        }
                    }
                }
            }
            if let Some(parent) = &b.parent
                && self.buildings.iter().any(|p| p.id == *parent && p.parent.is_some())
            {
                problems.push(format!("building `{}` is a sub-building of `{parent}`, which is a sub-building itself; only one level is allowed", b.id));
            }
            if b.capacity == Some(0) {
                problems.push(format!("building `{}` has capacity 0; leave it out instead", b.id));
            }
            if b.capacity.is_some() != b.overflow_loss_a_day.is_some() {
                problems.push(format!("building `{}` needs both `capacity` and `overflow_loss_a_day`, or neither", b.id));
            }
            if let Some(s) = b.overflow_loss_a_day.filter(|s| !(0.0..=1.0).contains(s)) {
                problems.push(format!("building `{}` has `overflow_loss_a_day` {s}; it must be from 0 to 1", b.id));
            }
            if b.market.is_some_and(|m| m.sales_per_day == 0) {
                problems.push(format!("building `{}` is a `market` that sells nothing; `sales_per_day` must be above 0", b.id));
            }
            if b.market.is_some() && !b.consumes.is_empty() {
                problems.push(format!("building `{}` is a market, so it can't consume anything", b.id));
            }
            if b.wagons.is_some_and(|w| w.count == 0 || w.capacity == 0) {
                problems.push(format!("building `{}` has `wagons` with a `count` or `capacity` of 0; both must be above 0", b.id));
            }
            if b.port.is_some_and(|p| p.cargo_per_day == 0 || !(p.buys_at > 0.0 && p.buys_at <= 1.0) || p.sells_at < 1.0) {
                problems.push(format!("building `{}` is a `port` with a `cargo_per_day` of 0, a `buys_at` outside 0 to 1 or a `sells_at` below 1", b.id));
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
            for w in &b.workers {
                if !population_ids.contains(w.population.as_str()) {
                    problems.push(format!("building `{}` workers refer to unknown population `{}`", b.id, w.population));
                }
                if w.count == 0 {
                    problems.push(format!("building `{}` has 0 `{}` workers; leave them out instead", b.id, w.population));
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

        let parents: HashSet<_> = self.buildings.iter().filter_map(|b| b.parent.as_deref()).collect();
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
            let keepers = s.buildings.iter().filter(|sb| buildings_by_id.get(sb.kind.as_str()).is_some_and(|b| b.capacity.is_some())).count();
            if keepers != 1 {
                problems.push(format!("settlement `{}` has {keepers} storage buildings (with `capacity`); it needs exactly one, which keeps its reserves", s.id));
            }
            let stewards = s
                .buildings
                .iter()
                .filter(|sb| buildings_by_id.get(sb.kind.as_str()).is_some_and(|b| b.kind == BuildingType::Treasury))
                .count();
            let capital = self.kingdoms.iter().any(|k| k.capital == s.id);
            if capital && stewards != 1 {
                problems.push(format!("settlement `{}` is a capital, so it needs exactly one steward's office, not {stewards}", s.id));
            }
            if !capital && stewards > 0 {
                problems.push(format!("settlement `{}` has a steward's office, but only a kingdom's capital may", s.id));
            }
            let mut used: BTreeMap<&str, u32> = BTreeMap::new();
            let mut kinds = HashSet::new();
            for sb in &s.buildings {
                if !kinds.insert(sb.kind.as_str()) {
                    problems.push(format!("settlement `{}` lists building `{}` twice; raise its count instead", s.id, sb.kind));
                }
                if sb.count == 0 && !buildings_by_id.get(sb.kind.as_str()).is_some_and(|b| b.wagons.is_some()) {
                    problems.push(format!("settlement `{}` has 0 `{}`; leave it out instead", s.id, sb.kind));
                }
                let Some(b) = buildings_by_id.get(sb.kind.as_str()) else {
                    problems.push(format!("settlement `{}` has unknown building `{}`", s.id, sb.kind));
                    continue;
                };
                if sb.parent != b.parent {
                    match (&b.parent, &sb.parent) {
                        (Some(parent), _) => problems.push(format!(
                            "settlement `{}` lists `{}` outside a `{parent}`; put it in that building's `sub_buildings`",
                            s.id, sb.kind
                        )),
                        (None, Some(parent)) => problems.push(format!(
                            "settlement `{}` lists `{}` in the `sub_buildings` of `{parent}`, but it isn't one of its sub-buildings",
                            s.id, sb.kind
                        )),
                        (None, None) => {}
                    }
                }
                if parents.contains(sb.kind.as_str()) && sb.count != 1 {
                    problems.push(format!("settlement `{}` has {} `{}`; a town has only one, so leave `count` out", s.id, sb.count, sb.kind));
                }
                if sb.treasury.is_some() && b.kind != BuildingType::Treasury {
                    problems.push(format!("settlement `{}` `{}` has a `treasury`, but only a steward's office may", s.id, sb.kind));
                }
                if let Some(treasury) = &sb.treasury {
                    check_coins(&mut problems, &format!("settlement `{}` `{}` treasury", s.id, sb.kind), treasury);
                }
                if let Some(worked) = sb.worked_days {
                    match b.season {
                        None => problems.push(format!("settlement `{}` `{}` has `worked_days`, but only seasonal buildings may", s.id, sb.kind)),
                        Some(season) if dated && calendar.has(season.sow) && calendar.has(season.harvest) => {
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
                    if b.capacity.is_none() {
                        problems.push(format!("{what}: only storage buildings (with `capacity`) hold a stockpile"));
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
            if land.name != s.name {
                problems.push(format!(
                    "settlement `{}` is named `{}` but its land `{}` is named `{}`; they must match",
                    s.id, s.name, s.land, land.name
                ));
            }
        }

        let settlements_by_id: HashMap<_, _> = self.settlements.iter().map(|s| (s.id.as_str(), s)).collect();

        let mut household_classes = HashSet::new();
        for c in &self.households.classes {
            let what = format!("households of class `{}`", c.class);
            if !household_classes.insert(c.class.as_str()) {
                problems.push(format!("{what} are listed twice"));
            }
            match self.populations.iter().find(|p| p.id == c.class) {
                None => problems.push(format!("{what}: unknown population class")),
                Some(p) => {
                    for id in [&c.lifestyle, &c.jobless_lifestyle, &c.goods.lifestyle] {
                        if !p.lifestyles.iter().any(|l| l.id == *id) {
                            problems.push(format!("{what} have unknown lifestyle `{id}`"));
                        }
                    }
                    for size in c.sizes.keys() {
                        if !p.lifestyles.iter().any(|l| l.households.iter().any(|h| h.size == *size)) {
                            problems.push(format!("{what} have size {size}, which their class doesn't list"));
                        }
                    }
                }
            }
            if c.sizes.values().all(|&share| share == 0) {
                problems.push(format!("{what} need a size with a share above 0"));
            }
            if c.goods.least_days > c.goods.most_days {
                problems.push(format!("{what} have `least_days` above `most_days`"));
            }
            check_coins(&mut problems, &format!("{what} `coins_up_to`"), &c.coins_up_to);
            for id in c.jobless.keys() {
                if !settlements_by_id.contains_key(id.as_str()) {
                    problems.push(format!("{what} without a job live in unknown settlement `{id}`"));
                }
            }
        }
        let built: HashSet<_> = self.settlements.iter().flat_map(|s| &s.buildings).map(|b| b.kind.as_str()).collect();
        let needed: BTreeSet<_> =
            self.buildings.iter().filter(|b| built.contains(b.id.as_str())).flat_map(|b| &b.workers).map(|w| w.population.as_str()).collect();
        for class in needed {
            if !household_classes.contains(class) {
                problems.push(format!("settlements need `{class}` workers, but `{HOUSEHOLDS_FILE}` doesn't say how to make their households"));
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

        let year = calendar.year_days();
        let has_port = |id: &str| {
            settlements_by_id.get(id).is_some_and(|s| {
                s.buildings.iter().any(|b| self.buildings.iter().any(|k| k.id == b.kind && k.kind == BuildingType::Port))
            })
        };
        let check_plan = |problems: &mut Vec<String>, what: &str, town: &str, plan: &StockPlanDef| {
            let mut imported: Vec<String> = Vec::new();
            let mut exported: Vec<String> = Vec::new();
            let mut check_links = |problems: &mut Vec<String>, links: &[TradeLinkDef], verb: &str, import: bool| {
                for link in links {
                    let other = link.town();
                    if !settlements_by_id.contains_key(other) {
                        problems.push(format!("{what} {verb} unknown settlement `{other}`"));
                        continue;
                    }
                    match link {
                        TradeLinkDef::Town(_) if other == town => problems.push(format!("{what} {verb} itself")),
                        TradeLinkDef::Port(_) if !has_port(other) => problems.push(format!("{what} {verb} `{other}`, which has no port")),
                        TradeLinkDef::Town(_) if import => imported.push(other.to_string()),
                        TradeLinkDef::Town(_) => {
                            if exported.iter().any(|t| t == other) {
                                problems.push(format!("{what} exports to `{other}` twice; one stock backs each town"));
                            }
                            exported.push(other.to_string());
                        }
                        TradeLinkDef::Port(_) => {}
                    }
                }
            };
            let mut placed: Vec<String> = Vec::new();
            let mut check_uses = |problems: &mut Vec<String>, uses: &[LocalUseDef]| {
                for local in uses {
                    let name = match local {
                        LocalUseDef::Households => "households".to_string(),
                        LocalUseDef::Building(kind) => {
                            if !self.buildings.iter().any(|k| &k.id == kind) {
                                problems.push(format!("{what} supplies unknown building `{kind}`"));
                            }
                            kind.clone()
                        }
                    };
                    if placed.contains(&name) {
                        problems.push(format!("{what} supplies `{name}` from two stocks; one stock backs each use"));
                    }
                    placed.push(name);
                }
            };
            for block in &plan.blocks {
                check_uses(problems, &block.uses);
            }
            check_uses(problems, &plan.shared_uses);
            for block in &plan.blocks {
                match block.keep {
                    StockKeepDef::Days(days) if days == 0 || days > year => {
                        problems.push(format!("{what} keeps {days} days; it must be from 1 to {year}"))
                    }
                    StockKeepDef::Amount(0) => problems.push(format!("{what} keeps a block of 0")),
                    _ => {}
                }
                check_links(problems, &block.imports, "imports from", true);
                check_links(problems, &block.exports, "exports to", false);
            }
            check_links(problems, &plan.shared, "exports to", false);
            for t in exported.iter().filter(|t| imported.contains(t)) {
                problems.push(format!("{what} both imports from and exports to `{t}`; it may only do one"));
            }
        };
        let check_stock = |problems: &mut Vec<String>, what: &str, town: &str, stock: &StockDef| {
            for (resource, plan) in stock {
                if !resource_ids.contains(resource.as_str()) {
                    problems.push(format!("{what} has a stock plan for unknown resource `{resource}`"));
                }
                check_plan(problems, &format!("{what} `{resource}`"), town, plan);
            }
        };
        for k in &self.kingdoms {
            for other in &k.pacts {
                if !kingdom_ids.contains(other.as_str()) || *other == k.id {
                    problems.push(format!("kingdom `{}` has a pact with `{other}`, which is not another kingdom", k.id));
                }
            }
        }
        for s in &self.settlements {
            for b in s.buildings.iter().filter(|b| !b.stock.is_empty()) {
                let what = format!("settlement `{}` building `{}`", s.id, b.kind);
                if !self.buildings.iter().any(|k| k.id == b.kind && k.kind == BuildingType::Trade) {
                    problems.push(format!("{what} has a stock plan; only a Trade building takes one"));
                }
                check_stock(&mut problems, &what, &s.id, &b.stock);
            }
        }
        self.check_agreements(&mut problems, &resource_ids, &settlements_by_id);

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
            let pair = if r.from < r.to { (r.from.as_str(), r.to.as_str()) } else { (r.to.as_str(), r.from.as_str()) };
            if !road_pairs.insert(pair) {
                problems.push(format!("road between `{}` and `{}` is listed twice", r.from, r.to));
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
                        LifestyleHappiness(l.happiness),
                        LifestyleNeeds(sizes),
                    ))
                    .id();
                lifestyle_entity.insert((p.id.as_str(), l.id.as_str()), (lifestyle, l.happiness));
            }
            let mut ways: Vec<(Entity, f32)> = p.lifestyles.iter().map(|l| lifestyle_entity[&(p.id.as_str(), l.id.as_str())]).collect();
            ways.sort_by(|a, b| b.1.total_cmp(&a.1));
            let population = world
                .spawn((
                    PopulationId(p.id.clone()),
                    PopulationName(p.name.clone()),
                    PopulationLifestyles(ways.into_iter().map(|(l, _)| l).collect()),
                    PopulationHappinessDays { decline: p.decline_days, recovery: p.recovery_days },
                    PopulationMigration {
                        jobless_days: p.migration.jobless_days,
                        unhappy_below: p.migration.unhappy_below,
                        happier_by: p.migration.happier_by,
                        leaving_share: p.migration.leaving_share,
                        foreign: p.migration.foreign,
                    },
                ))
                .id();
            population_entity.insert(p.id.as_str(), population);
        }
        let groups = |list: &[WorkersDef]| -> Vec<WorkerGroup> {
            let of = |w: &WorkersDef| WorkerGroup { population: population_entity[w.population.as_str()], count: w.count, wage: coinage.worth(&coins(&w.wage)) };
            list.iter().map(of).collect()
        };
        let mut building_kind_entity = HashMap::new();
        for b in &self.buildings {
            let mut kind = world.spawn((
                BuildingKindId(b.id.clone()),
                BuildingKindName(b.name.clone()),
                BuildingKindDescription(b.description.clone()),
                BuildingKindType(b.kind),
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
            if let Some(m) = b.market {
                kind.insert((BuildingKindMarketplace, BuildingKindLogistics(m.sales_per_day)));
            }
            if b.kind == BuildingType::Trade {
                kind.insert(BuildingKindTradingHall);
            }
            if let Some(p) = b.port {
                kind.insert((BuildingKindPort { buys_at: p.buys_at, sells_at: p.sells_at }, BuildingKindLogistics(p.cargo_per_day)));
            }
            if let Some(w) = b.wagons {
                kind.insert(BuildingKindWagons { count: w.count, capacity: w.capacity });
            }
            if !b.workers.is_empty() {
                kind.insert(BuildingKindWorkers(groups(&b.workers)));
            }
            if let (Some(capacity), Some(loss)) = (b.capacity, b.overflow_loss_a_day) {
                kind.insert((BuildingKindCapacity(capacity), BuildingKindOverflowLoss(loss)));
            }
            building_kind_entity.insert(b.id.as_str(), kind.id());
        }
        let mut land_entities = HashMap::new();
        for land in &self.lands {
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
                    SettlementStockOutcomes::default(),
                    SettlementTrades::default(),
                    SettlementMigration::default(),
                ))
                .id();
            settlement_entities.insert(s.id.as_str(), entity);
            for b in &s.buildings {
                let mut building = world.spawn((
                    BuildingSettlement(entity),
                    BuildingOfKind(building_kind_entity[b.kind.as_str()]),
                    BuildingCount(b.count),
                    BuildingEnabled(b.enabled),
                    BuildingStaff::default(),
                ));
                if let Some(parent) = &b.parent {
                    building.insert(BuildingManagedBy(building_entities[&(s.id.as_str(), parent.as_str())]));
                }
                building_entities.insert((s.id.as_str(), b.kind.as_str()), building.id());
                let kind = self.buildings.iter().find(|k| k.id == b.kind);
                if kind.is_some_and(|k| k.capacity.is_some()) {
                    building.insert((BuildingKeeper, BuildingNeeds::default(), BuildingDemands::default(), BuildingReserves::default(), BuildingProvisions::default()));
                }
                if kind.is_some_and(|k| k.kind == BuildingType::Treasury) {
                    building.insert(BuildingTreasury(b.treasury.as_ref().map(&coins).unwrap_or_default()));
                }
                if kind.is_some_and(|k| k.market.is_some() || k.port.is_some()) {
                    building.insert(BuildingLogistics::default());
                }
                if kind.is_some_and(|k| k.port.is_some()) {
                    building.insert(BuildingPortHold::default());
                }
                if let Some(per_days) = kind.and_then(|k| k.per_days) {
                    building.insert(BuildingCycle::running(per_days));
                }
                if kind.is_some_and(|k| k.season.is_some()) {
                    building.insert(b.worked_days.map_or(BuildingCrop::Resting, |days| BuildingCrop::Growing { worked: days as f32 }));
                }
                if kind.is_some_and(|k| !k.consumes.is_empty()) {
                    building.insert(BuildingSupplied(1.0));
                }
                let stockpile = amounts_by_id(&b.stockpile);
                if kind.is_some_and(|k| k.capacity.is_some()) {
                    building.insert((BuildingStockpile(stockpile.clone()), BuildingRot::default()));
                }

                building.insert(BuildingHistory { held: stockpile, ..Default::default() });
            }
        }
        let coin_values = self.currencies.iter().map(|c| (c.id.as_str(), c.value)).collect();
        for h in self.households.generate(&self.settlements, &self.buildings, &self.populations, &coin_values) {
            let (lifestyle, happiness) = lifestyle_entity[&(h.class, h.lifestyle)];
            let mut household = world.spawn((
                HouseholdSettlement(settlement_entities[h.settlement]),
                HouseholdClass(population_entity[h.class]),
                HouseholdLifestyle(lifestyle),
                HouseholdSize(h.size),
                HouseholdInventory(h.inventory.iter().map(|(&id, &n)| (resource_entity[id], n)).collect()),
                HouseholdCoins(coinage.coins(h.money)),
                HouseholdFed(1.0),
                HouseholdHappiness(happiness),
                HouseholdJobless::default(),
            ));
            if let Some(job) = h.job {
                household.insert(HouseholdJob(building_entities[&(h.settlement, job)]));
            }
        }
        let mut kingdom_entities = HashMap::new();
        for k in &self.kingdoms {
            let kingdom = world
                .spawn((
                    KingdomId(k.id.clone()),
                    KingdomName(k.name.clone()),
                    KingdomCapital(settlement_entities[k.capital.as_str()]),
                ))
                .id();
            kingdom_entities.insert(k.id.as_str(), kingdom);
            for land in &k.lands {
                world.entity_mut(land_entities[land.as_str()]).insert(LandKingdom(kingdom));
            }
            for s in self.settlements.iter().filter(|s| k.lands.contains(&s.land)) {
                world.entity_mut(settlement_entities[s.id.as_str()]).insert(SettlementKingdom(kingdom));
            }
        }
        let links = |defs: &[TradeLinkDef]| -> Vec<TradeLink> {
            defs.iter()
                .map(|l| match l {
                    TradeLinkDef::Town(t) => TradeLink::Town(settlement_entities[t.as_str()]),
                    TradeLinkDef::Port(t) => TradeLink::Port(settlement_entities[t.as_str()]),
                })
                .collect()
        };
        let uses = |defs: &[LocalUseDef]| -> Vec<LocalUse> {
            defs.iter()
                .map(|u| match u {
                    LocalUseDef::Households => LocalUse::Households,
                    LocalUseDef::Building(kind) => LocalUse::Building(building_kind_entity[kind.as_str()]),
                })
                .collect()
        };
        let plan = |def: &StockPlanDef| -> StockPlan {
            StockPlan {
                blocks: def
                    .blocks
                    .iter()
                    .map(|b| StockBlock {
                        keep: match b.keep {
                            StockKeepDef::Days(d) => StockKeep::Days(d),
                            StockKeepDef::Amount(a) => StockKeep::Amount(a),
                        },
                        imports: links(&b.imports),
                        exports: links(&b.exports),
                        uses: uses(&b.uses),
                    })
                    .collect(),
                shared: links(&def.shared),
                shared_uses: uses(&def.shared_uses),
            }
        };
        for k in &self.kingdoms {
            let mut pacts: BTreeSet<Entity> = k.pacts.iter().map(|p| kingdom_entities[p.as_str()]).collect();
            pacts.extend(self.kingdoms.iter().filter(|o| o.pacts.contains(&k.id)).map(|o| kingdom_entities[o.id.as_str()]));
            world.entity_mut(kingdom_entities[k.id.as_str()]).insert(KingdomPacts(pacts));
        }
        for s in &self.settlements {
            let mut stock: BTreeMap<Entity, StockPlan> =
                s.stock().into_iter().flatten().map(|(id, def)| (resource_entity[id.as_str()], plan(def))).collect();
            for r in &self.resources {
                stock.entry(resource_entity[r.id.as_str()]).or_default();
            }
            world.entity_mut(settlement_entities[s.id.as_str()]).insert(SettlementStock(stock));
        }
        for a in &self.agreements {
            let kind = match a.kind {
                AgreementKindDef::Town => AgreementKind::Town,
                AgreementKindDef::PortSale => AgreementKind::PortSale,
                AgreementKindDef::PortPurchase => AgreementKind::PortPurchase,
            };
            world.spawn((
                AgreementRoute { kind, from: settlement_entities[a.from.as_str()], to: settlement_entities[a.to.as_str()] },
                AgreementResource(resource_entity[a.resource.as_str()]),
                match a.mode {
                    AgreementModeDef::Auto { refill, hold } => AgreementMode::Auto { refill, hold },
                    AgreementModeDef::Fixed(daily) => AgreementMode::Fixed(daily),
                },
                AgreementCarts::default(),
                AgreementAim::default(),
                AgreementHistory::default(),
            ));
        }
        let position = |id: &str| self.settlements.iter().find(|s| s.id == id).map(|s| s.position);
        for r in &self.roads {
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

fn is_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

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
