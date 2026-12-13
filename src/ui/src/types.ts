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

/** Some coins of one currency (`currencies.ron`). Lists of them have the most valuable first. */
export interface CoinsView {
  id: string;
  name: string;
  /** The colour of its icon, as `#rrggbb`. */
  color: string;
  amount: number;
}

/** A kind of building (`buildings.ron`): what it produces (empty for storage). */
export interface BuildingKindRefView {
  id: string;
  name: string;
  produces: ResourceRefView[];
}

/** What a building holds of one resource in its internal storage, out of its room for it. */
export interface InternalStorageView {
  /** The resource's id and name. */
  id: string;
  name: string;
  amount: number;
  capacity: number;
}

/** Some workers of one population class (`populations.ron`), one from each household. */
export interface WorkersView {
  /** The population class's id and name. */
  id: string;
  name: string;
  count: number;
}

/** What a kingdom offers to sell and wants to buy. */
export interface MarketView {
  supply: ResourceAmountView[];
  demand: ResourceAmountView[];
  /** How much of anything it also buys from other kingdoms to resell overseas. */
  resale: number;
}

/** What a carters' yard did today, in goods. */
export interface CartsView {
  /** How many carts it has a driver for, extra workers too. */
  count: number;
  /** How many of them extra workers drive, out of how many it has work for. */
  extraFilled: number;
  extraOpen: number;
  /** How many of them are on the road to other towns and back. */
  away: number;
  /** How many goods one that is home moves a day, and all of them together. */
  perCart: number;
  capacity: number;
  /** Brought to the market, brought to buildings that consume it, and collected from those that made it. */
  market: number;
  supplies: number;
  collecting: number;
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
}

/** A building a settlement has built (`settlements.ron` → `buildings`). */
export interface BuildingView {
  kind: BuildingKindRefView;
  /** The id of the ground it stands on; null if it needs none. */
  groundId: string | null;
  /** How many of them; every amount here is for all of them together. */
  count: number;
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
  /** What its carts did today; null without carts. */
  carts: CartsView | null;
  /** For the storehouses that keep the town's reserves: what the town wants from the rest of the kingdom. */
  demands: ResourceAmountView[];
  /** Whether it is the steward's office, which runs the kingdom's trade (only in a capital). */
  stewards: boolean;
  /** The carts its steward has on the road, out of how many they can direct; null for other buildings. */
  directs: { used: number; capacity: number } | null;
  /** Whether it is the market, where the town's households buy what they need. */
  retails: boolean;
  /** The coins the kingdom holds, in the steward's office; null elsewhere. */
  treasury: CoinsView[] | null;
  /** What the kingdom offers and wants today; only on the steward's office and ports. */
  market: MarketView | null;
  /** What it holds of its own: output not yet collected, goods it will consume, or what is on the market's shelves. Empty for the rest. */
  internalStorage: InternalStorageView[];
  /** How much of what it consumes it had today, from 0 to 1; null if it consumes nothing. */
  supplied: number | null;
  /** Who works it: how many of each class it needs. */
  workers: WorkersView[];
  /** How many workers it got today, out of how many it needs. */
  staffAssigned: number;
  staffNeeded: number;
  /** What it is for. */
  description: string;
  /** What building more of it takes and brings; null if the player can't. */
  construction: ConstructionView | null;
  /** The ones being built, the first ordered first. */
  sites: SiteView[];
}

/** What it takes to build one more of a building, and what that one adds. */
export interface ConstructionView {
  /** How many days it takes with all its builders doing a full day's work. */
  days: number;
  builders: number;
  /** What all its builders are paid for all those days. */
  wages: CoinsView[];
  materials: ResourceAmountView[];
  /** How many the player can order at a time. */
  mostAtOnce: number;
  /** What one adds, with all its workers doing a full day's work. */
  adds: {
    /** For a market: the goods it can sell a day, and how many its shelves hold; null elsewhere. */
    sales: number | null;
    shelves: number | null;
    /** The workers it needs once built, and what they are paid a day, all together. */
    jobs: number;
    wages: CoinsView[];
  };
}

/** One more building being built. */
export interface SiteView {
  /** The materials it still waits for; empty once building can start. */
  lacks: ResourceAmountView[];
  builders: number;
  buildersNeeded: number;
  /** The share of the work done, from 0 to 1. */
  done: number;
  /** How many more days it takes at today's pace; null if nobody worked on it today. */
  daysLeft: number | null;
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
  /** What rotted in it; empty if it stores nothing. */
  rotted: ResourceAmountView[];
  /** What it sold, for `earned`: the market to households, the steward's office to other kingdoms, the port overseas. */
  sold: ResourceAmountView[];
  earned: CoinsView[];
  /** What it bought, for `spent`: the steward's office from other kingdoms, the port from them or from overseas. */
  bought: ResourceAmountView[];
  spent: CoinsView[];
  /** The goods it handled, out of how many it could: moved by the carters' yard, sold by the market or shipped by a port; for the steward's office, the carts on the road, added up over the days. Null elsewhere. */
  moved: { used: number; capacity: number } | null;
  /** How much more (or less, below 0) of each resource it holds than at the start; null if it stores nothing. */
  stockChange: { id: string; name: string; change: number }[] | null;
}

/** Goods held: a storage building's, or a settlement's (all its storage buildings together). */
export interface StockpileView {
  capacity: number;
  used: number;
  goods: ResourceAmountView[];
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

/** Some of a town's carts on a trip to another town and back. */
export interface ConvoyView {
  id: number;
  carts: number;
  /** The settlement the carts are from, and the one they are sent to. */
  home: { id: string; name: string };
  to: { id: string; name: string };
  /** What they carry or were sent to fetch. */
  resource: ResourceRefView;
  /** How much of it; 0 on the way home after a delivery. */
  amount: number;
  /** Whether they come home with the goods, rather than take them away. */
  isFetching: boolean;
  /** Whether the goods are to be sold overseas. */
  isExport: boolean;
  /** Days until the goods arrive (0: they wait to be unloaded), and until the carts are home. */
  arrivesIn: number;
  homeIn: number;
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
  /** What the town uses, good by good, and whether it makes it or has it brought in. */
  supply: SupplyView[];
}

/** How a town is supplied with one resource it uses, everything a day. */
export interface SupplyView {
  id: string;
  name: string;
  /** What its households can buy with their wages and what its buildings consume. */
  uses: number;
  /** What its buildings make as well staffed as today, a harvest spread over the whole year. */
  makes: number;
  /** What came in from its own kingdom, other kingdoms and overseas, and what it sent away, on average over the last year. */
  fromKingdom: number;
  fromAbroad: number;
  fromOverseas: number;
  sent: number;
  /** Whether those averages cover a whole year. */
  isFullYear: boolean;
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
  /** What it offers other kingdoms and wants from them today; null without a steward's office. */
  market: MarketView | null;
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
export type ActionKind = "consumed" | "produced" | "rotted" | "paid" | "hired" | "letGo" | "retailed" | "delivered" | "supplied" | "built" | "shipped" | "received" | "sold" | "bought";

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
  /** The name of the building it happened to (for `delivered`, the one the goods left). */
  building: string;
  kind: ActionKind;
  goods: ResourceAmountView[];
  /** For `delivered` and `supplied`: the name of the building the goods went to. */
  to: string | null;
  /** For `shipped`: the town the goods went to; for `received`, the town they came from. */
  otherSettlement: string | null;
  /** For `sold` and `bought`: the other kingdom (null: overseas). */
  otherKingdom: string | null;
  /** The money paid, for trade, wages and what the market sold. */
  money: CoinsView[] | null;
  /** For `hired` and `letGo`: how many extra workers. */
  workers: number | null;
  /** For `built`: how many buildings. */
  count: number | null;
}
