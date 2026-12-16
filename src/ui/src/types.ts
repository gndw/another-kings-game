// Mirrors `sim::view` (Rust). Keep in sync by hand for now.

export type Point = [number, number];

/** A point on a river: x, y and the river's full width there, in map units. */
export type RiverPoint = [number, number, number];

export interface Polygon {
  outer: Point[];
  holes?: Point[][];
}

/** A short reference to a resource (`resources.ron`). */
export interface ResourceRefView {
  id: string;
  name: string;
}

/** An amount of a resource: produced, consumed, held or owed. */
export interface ResourceAmountView {
  id: string;
  name: string;
  amount: number;
}

/** An amount of a resource a day, not rounded. */
export interface ResourceRateView {
  id: string;
  name: string;
  amount: number;
}

/** Some coins of one currency (`currencies.ron`). Lists of them have the most valuable first. */
export interface CoinsView {
  id: string;
  name: string;
  /** The colour of its icon, as `#rrggbb`. */
  color: string;
  amount: number;
}

/** A sum of money counted in the most valuable currency alone, so a fraction of its coin. */
export interface MoneyView {
  id: string;
  name: string;
  /** The colour of its icon, as `#rrggbb`. */
  color: string;
  amount: number;
}

/** A town's money a day, in the most valuable currency. */
export interface BalanceView {
  /** What its buildings owe their workers a day, at today's staff. */
  wages: MoneyView;
  /** What its Market took a day over the last week. */
  market: MoneyView;
  /** What its steward's office holds, if it has one: the kingdom's treasury. */
  treasury: MoneyView | null;
}

/** A kind of building (`buildings.ron`): what it produces (empty for storage). */
export interface BuildingKindRefView {
  id: string;
  name: string;
  produces: ResourceRefView[];
}

/** Some workers of one population class (`populations.ron`), one from each household. */
export interface WorkersView {
  /** The population class's id and name. */
  id: string;
  name: string;
  /** How many it needs. */
  count: number;
  /** How many work there today. */
  assigned: number;
}

/** What a building is producing, and what comes in next. */
export interface ProductionView {
  /** Days each of them takes to make a batch, taking turns; null if it produces by season. */
  perDays: number | null;
  /** Days until the next batch or day of harvest comes in, or, if nothing grows, until it sows. */
  daysLeft: number;
  /** How many of them bring it in; 0 for a seasonal building with nothing growing. */
  ready: number;
  /** What they will bring in if all the work is done from here on: the whole crop while it grows, a day's part of it during the harvest; empty if nothing grows. */
  expected: ResourceAmountView[];
  /** During a harvest, how many days of it are still to come; null otherwise. */
  harvestDaysLeft: number | null;
  /** For a seasonal building, the next sowing or first day of harvest. */
  day: number | null;
  monthName: string | null;
  /** What it makes a day at its pace: for batches, at the work done a day over its last cycle; for a crop, at today's work, the harvest spread over the year. */
  pace: ResourceRateView[];
}

/** How many days of its needs a town keeps in reserve, which the player sets. */
export interface ReserveView {
  days: number;
  /** The most it can be set to; the least is 1. */
  maxDays: number;
}

/** A building a settlement has built (`settlements.ron` → `buildings`). */
export interface BuildingView {
  kind: BuildingKindRefView;
  /** The id of the ground it stands on; null if it needs none. */
  groundId: string | null;
  /** How many of them; every amount here is for all of them together. */
  count: number;
  /** Whether it is turned on; turned off, it does none of its work. */
  enabled: boolean;
  /** Acres of its ground it takes; null if it needs no ground. */
  acres: number | null;
  /** How much it stores; null if it stores nothing. */
  capacity: number | null;
  /** What it holds now, out of `capacity`; null if it stores nothing. */
  stockpile: StockpileView | null;
  /** What it is producing; null if it produces nothing. */
  production: ProductionView | null;
  /** How many times as fast goods rot in it as they would with all its workers at full efficiency; null if it stores nothing. */
  rotSpeed: number | null;
  /** What is lost a day of the goods that don't fit in it; empty if all do. */
  overflowLosses: ResourceAmountView[];
  /** For the storehouses that keep the town's reserves: what the town is short of. */
  demands: ResourceAmountView[];
  /** For the same storehouses: the policy on how many days of its needs the town keeps; null elsewhere. */
  reserve: ReserveView | null;
  /** Whether it is the market, where the town's households buy what they need. */
  retails: boolean;
  /** Whether it is the trading hall, which shows what every town is short of. */
  trades: boolean;
  /** For the Carters' Yard: its wagons and what they do; null elsewhere. */
  wagons: WagonsView | null;
  /** For the port: what it ships and holds; null elsewhere. */
  port: PortView | null;
  /** The coins the kingdom holds, in the steward's office; null elsewhere. */
  treasury: CoinsView[] | null;
  /** How much of what it consumes it had today, from 0 to 1; null if it consumes nothing. */
  supplied: number | null;
  /** Who works it: how many of each class it needs. */
  workers: WorkersView[];
  /** How many workers it got today, out of how many it needs. */
  staffAssigned: number;
  staffNeeded: number;
  /** What it is for. */
  description: string;
}

/** What a building (all of its kind in a settlement) did over the last days, up to today. */
export interface BuildingStatsView {
  /** The id of its kind. */
  kindId: string;
  /** How many days these cover: those asked for, or fewer if its history is shorter. */
  days: number;
  /** How well its workers worked, 1 being a full day's work, on average; null where it has none. */
  efficiency: number | null;
  produced: ResourceAmountView[];
  consumed: ResourceAmountView[];
  /** What rotted in it or was lost for lack of room; empty if it stores nothing. */
  rotted: ResourceAmountView[];
  /** What wagons took out to other towns and brought in; empty but for the storehouse that keeps the reserves. */
  exported: ResourceAmountView[];
  imported: ResourceAmountView[];
  /** What the market sold to households, for `earned`. */
  sold: ResourceAmountView[];
  earned: CoinsView[];
  /** For the market, the goods it sold, out of how many it could, added up over the days. Null elsewhere. */
  moved: { used: number; capacity: number } | null;
  /** How much more (or less, below 0) of each resource it holds than at the start; null if it stores nothing. */
  stockChange: { id: string; name: string; change: number }[] | null;
}

/** Goods held: a storage building's, or a settlement's (all its storage buildings together). */
export interface StockpileView {
  capacity: number;
  used: number;
  goods: ResourceAmountView[];
  /** Room kept for the town's reserves, filled or not. */
  reserveRoom: number;
  /** Room kept for the town's reserves that their goods don't fill yet; no other good can take it. */
  reserved: number;
  /** The same, good by good; only those with some. */
  reservedGoods: ResourceAmountView[];
}

/** A ground a land holds (`grounds.ron`), in acres, with the kinds of building that stand on it. */
export interface LandGroundView {
  id: string;
  name: string;
  acres: number;
  /** Acres taken by the land's settlement's buildings; the rest is free. */
  usedAcres: number;
  buildings: BuildingKindRefView[];
}

export interface LandView {
  id: string;
  name: string;
  territory: Polygon[];
  settlementId: string | null;
  /** The kingdom holding this land; null when unclaimed. */
  kingdom: KingdomRefView | null;
  grounds: LandGroundView[];
}

export interface SettlementView {
  id: string;
  name: string;
  landId: string;
  position: Point;
  /** Capitals get the full marker on the map; other settlements a small dot. */
  isCapital: boolean;
}

/** A road between two settlements (`roads.ron`). `points` runs from one settlement, through any bends, to the other. */
export interface RoadView {
  id: string;
  settlementIds: [string, string];
  points: Point[];
}

/** A river (`map.ron`). `points` runs from its source to its mouth. */
export interface RiverView {
  id: string;
  name: string;
  points: RiverPoint[];
}

/** A mountain (`map.ron`): `position` is the middle of its foot; the peak is `height` above it. */
export interface MountainView {
  position: Point;
  width: number;
  height: number;
}

/** A forest (`map.ron`). Each tree is `[x, y, size]`: the foot of its trunk and its height. */
export interface ForestView {
  id: string;
  name: string;
  /** Round crowns or pointed pines. */
  kind: "broadleaf" | "pine";
  trees: [number, number, number][];
}

/** A hill (`map.ron`): `position` is the middle of its foot; its top is `height` above it. */
export interface HillView {
  position: Point;
  width: number;
  height: number;
}

/** A marsh: each reed tuft is `[x, y, size]` (its foot and height). */
export interface MarshView {
  id: string;
  reeds: [number, number, number][];
}

/** Farmland: each plot is `[x, y, width, height, angle]` (centre, size, turn in degrees, clockwise). */
export interface FieldView {
  id: string;
  plots: [number, number, number, number, number][];
}

export interface MapView {
  lands: LandView[];
  settlements: SettlementView[];
  roads: RoadView[];
  rivers: RiverView[];
  /** Back to front: draw them in this order. */
  mountains: MountainView[];
  forests: ForestView[];
  /** Back to front: draw them in this order. */
  hills: HillView[];
  marshes: MarshView[];
  fields: FieldView[];
}

/** A short reference to a kingdom, embedded wherever a holder is shown. */
export interface KingdomRefView {
  id: string;
  name: string;
}

/** A row of the Lands screen (`get_lands`). */
export interface LandRowView {
  id: string;
  name: string;
  settlementId: string | null;
  settlementName: string | null;
  /** The kingdom holding this land; null when unclaimed. */
  kingdom: KingdomRefView | null;
  grounds: LandGroundView[];
}

/** A row of the Settlements screen (`get_settlements`). */
export interface SettlementRowView {
  id: string;
  name: string;
  landId: string;
  landName: string;
  /** The kingdom holding this settlement; null when unclaimed. */
  kingdom: KingdomRefView | null;
  isCapital: boolean;
  households: HouseholdsView;
  buildings: BuildingView[];
  stockpile: StockpileView;
  /** What the town uses and makes, good by good. */
  supply: SupplyView[];
  /** What money it takes in and pays out a day; null where no kingdom rules. */
  balance: BalanceView | null;
  /** How many days away every other settlement is along the roads, by id; without those no roads lead to. */
  daysTo: Record<string, number>;
}

/** How much of one resource a town uses and makes, everything a day. */
export interface SupplyView {
  id: string;
  name: string;
  /** What its households can buy with their wages and what its buildings consume; 0 if it only makes it. */
  uses: number;
  /** How much of that its households buy. */
  householdUses: number;
  /** What its buildings make as well staffed as today, a harvest spread over the whole year. */
  makes: number;
  /** What its buildings that are on would make with all their workers at full health. */
  potential: number;
  /** What other towns are agreed to send it a day, and what came in a day of late. */
  imports: number;
  imported: number;
  /** What it is agreed to send other towns a day, and what reached them a day of late. */
  exports: number;
  exported: number;
}

/** A settlement's households, all together. */
export interface HouseholdsView {
  count: number;
  /** How many of each population class, by name. */
  classes: HouseholdClassView[];
  /** How many live each lifestyle, the most efficient first. */
  lifestyles: HouseholdLifestyleView[];
  /** Everyone in them, working or not. */
  people: number;
  /** How many have a job. */
  employed: number;
  /** What they own, all together. */
  goods: ResourceAmountView[];
  /** The coins they have, all together. */
  coins: CoinsView[];
}

/** How many households of one population class live in a settlement. */
export interface HouseholdClassView {
  id: string;
  name: string;
  count: number;
}

/** How many of a settlement's households live one lifestyle (`populations.ron`). */
export interface HouseholdLifestyleView {
  id: string;
  name: string;
  /** The colour to show it in, as `#rrggbb`. */
  color: string;
  /** How well it lets one work, 1 being a full day's work. */
  efficiency: number;
  count: number;
}

/** A row of the Kingdoms screen (`get_kingdoms`). */
export interface KingdomRowView {
  id: string;
  name: string;
  capitalId: string;
  capitalName: string;
  landCount: number;
  settlementCount: number;
  /** The coins in its steward's office. */
  treasury: CoinsView[];
}

/** The date and the time controls (`get_clock`, and the `clock` event after each tick). */
export interface ClockView {
  year: number;
  /** From 1, in the order of `calendar.ron`'s months. */
  month: number;
  monthName: string;
  day: number;
  /** Days per second; one of `speeds`. */
  speed: number;
  paused: boolean;
  /** The speeds the player can pick, slowest first. Hotkeys 1, 2, 3… pick them in order. */
  speeds: number[];
}

/** What kind of thing happened, in the action log. */
export type ActionKind = "consumed" | "produced" | "rotted" | "paid" | "retailed" | "exported" | "imported" | "shipped";

/** One thing that happened on a land (`get_action_log`), newest first. */
export interface ActionLogEntryView {
  year: number;
  month: number;
  monthName: string;
  day: number;
  landId: string;
  /** The kingdom holding the settlement then; null if unclaimed. */
  kingdom: KingdomRefView | null;
  settlementId: string;
  /** The name of the building it happened to. */
  building: string;
  kind: ActionKind;
  goods: ResourceAmountView[];
  /** The money paid, for wages, what the market sold and goods bought from another kingdom. */
  money: CoinsView[] | null;
  /** The name of the other town, for goods sent to it or brought from it. */
  town: string | null;
}

/** A port, where merchants from overseas buy what towns export to it. */
export interface PortView {
  /** The share of the goods' price merchants pay, from 0 to 1. */
  buysAt: number;
  /** How much it can ship today, with its workers as they are. */
  shipsADay: number;
  /** How much it could ship a day with every worker there, at full health. */
  fullShipsADay: number;
  /** What it holds to ship, all exporters together. */
  hold: ResourceAmountView[];
  /** The most it holds before exports to it stop: a week of shipping. */
  holdLimit: number;
}

/** The wagons of a Carters' Yard. */
export interface WagonsView {
  count: number;
  /** How much each carries. */
  capacity: number;
  /** How many it has the carters for, if it is on. */
  usable: number;
  /** How many are on the road. */
  out: number;
  /** How full they went on their last trips, from 0 to 1, on average; null before any trip. */
  filled: number | null;
}

/** A short reference to a settlement. */
export interface TownRefView {
  id: string;
  name: string;
}

/** Why less comes in than agreed, as of today. */
export type AgreementShortfall = "none" | "sourceShort" | "noWagons" | "noRoad" | "unpaid" | "portFull";

/** One town sending another an amount of a good each day. */
export interface AgreementView {
  /** `"<from>><to>:<resource>"`. */
  id: string;
  from: TownRefView;
  to: TownRefView;
  resource: ResourceRefView;
  /** Whether it is an export, sent to the port in `to` to be sold overseas. */
  export: boolean;
  /** For a one-time shipment: how much it sends (also its `rate`) and how much of it came so far; it ends when all of it came. Null for a standing agreement. */
  once: { amount: number; delivered: number } | null;
  /** How much is agreed a day; for a one-time shipment, all it sends. */
  rate: number;
  /** How much came in a day, on average over the last `days` days. */
  deliveredADay: number;
  /** How many days `deliveredADay` covers: since it was made, up to a month. */
  days: number;
  /** How many days the quickest way takes (0 for an export from the port's own town); null if no road leads there. */
  daysAway: number | null;
  /** What is owed that no wagon has taken on yet. */
  owed: number;
  /** What wagons carry for it now. */
  inTransit: number;
  shortfall: AgreementShortfall;
  /** What the receiving kingdom pays for a day of it (for a one-time shipment, for all of it), if the towns are of two kingdoms; null within one. */
  costADay: CoinsView[] | null;
}

/** One trip of a wagon from a town to the next, and how full it went. */
export interface WagonLegView {
  from: string;
  to: string;
  loaded: number;
}

/** An ox-wagon of a Carters' Yard. */
export interface WagonView {
  /** `"<home id>#<number>"`. */
  id: string;
  number: number;
  home: TownRefView;
  capacity: number;
  /** At home, on the way to `town`, or on the way home from it. */
  place: "home" | "out" | "back";
  town: TownRefView | null;
  /** The day of the trip it is on, out of `days`; 0 at home. */
  day: number;
  days: number;
  cargo: ResourceAmountView[];
  /** Its last trips, oldest first. */
  legs: WagonLegView[];
}

/** Trade between towns (`get_trade`). */
export interface TradeView {
  agreements: AgreementView[];
  wagons: WagonView[];
  /** What one of each good costs a kingdom that buys it from another. */
  prices: ResourcePriceView[];
}

/** What one of a good costs, in the most valuable coin. */
export interface ResourcePriceView {
  id: string;
  price: MoneyView;
}
