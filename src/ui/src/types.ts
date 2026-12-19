export type Point = [number, number];

export type RiverPoint = [number, number, number];

export interface Polygon {
  outer: Point[];
  holes?: Point[][];
}

export interface ResourceRefView {
  id: string;
  name: string;
}

export interface ResourceAmountView {
  id: string;
  name: string;
  amount: number;
}

export interface ResourceRateView {
  id: string;
  name: string;
  amount: number;
}

export interface CoinsView {
  id: string;
  name: string;
  color: string;
  amount: number;
}

export interface MoneyView {
  id: string;
  name: string;
  color: string;
  amount: number;
}

export interface BalanceView {
  wages: MoneyView;
  market: MoneyView;
  treasury: MoneyView | null;
}

export interface BuildingKindRefView {
  id: string;
  name: string;
  produces: ResourceRefView[];
}

export interface WorkersView {
  id: string;
  name: string;
  count: number;
  assigned: number;
}

export interface ProductionView {
  perDays: number | null;
  daysLeft: number;
  ready: number;
  expected: ResourceAmountView[];
  harvestDaysLeft: number | null;
  day: number | null;
  monthName: string | null;
  pace: ResourceRateView[];
}

export type BuildingType = "Treasury" | "Market" | "Trade" | "Transport" | "Port" | "Storage" | "Management" | "Production";

export interface BuildingView {
  kind: BuildingKindRefView;
  buildingType: BuildingType | null;
  managedBy: string | null;
  groundId: string | null;
  count: number;
  enabled: boolean;
  acres: number | null;
  capacity: number | null;
  stockpile: StockpileView | null;
  production: ProductionView | null;
  rotSpeed: number | null;
  overflowLosses: ResourceAmountView[];
  demands: ResourceAmountView[];
  retails: boolean;
  trades: boolean;
  wagons: WagonsView | null;
  port: PortView | null;
  treasury: CoinsView[] | null;
  supplied: number | null;
  workers: WorkersView[];
  staffAssigned: number;
  staffNeeded: number;
  description: string;
}

export interface BuildingStatsView {
  kindId: string;
  days: number;
  produced: ResourceAmountView[];
  consumed: ResourceAmountView[];
  rotted: ResourceAmountView[];
  exported: ResourceAmountView[];
  imported: ResourceAmountView[];
  sold: ResourceAmountView[];
  earned: CoinsView[];
  moved: { used: number; capacity: number } | null;
  stockChange: { id: string; name: string; change: number }[] | null;
}

export interface StockpileView {
  capacity: number;
  used: number;
  goods: ResourceAmountView[];
  reserveRoom: number;
  reserved: number;
  reservedGoods: ResourceAmountView[];
}

export interface LandGroundView {
  id: string;
  name: string;
  acres: number;
  usedAcres: number;
  buildings: BuildingKindRefView[];
}

export interface LandView {
  id: string;
  name: string;
  territory: Polygon[];
  settlementId: string | null;
  kingdom: KingdomRefView | null;
  grounds: LandGroundView[];
}

export interface SettlementView {
  id: string;
  name: string;
  landId: string;
  position: Point;
  isCapital: boolean;
}

export interface RoadView {
  id: string;
  settlementIds: [string, string];
  points: Point[];
}

export interface RiverView {
  id: string;
  name: string;
  points: RiverPoint[];
}

export interface MountainView {
  position: Point;
  width: number;
  height: number;
}

export interface ForestView {
  id: string;
  name: string;
  kind: "broadleaf" | "pine";
  trees: [number, number, number][];
}

export interface HillView {
  position: Point;
  width: number;
  height: number;
}

export interface MarshView {
  id: string;
  reeds: [number, number, number][];
}

export interface FieldView {
  id: string;
  plots: [number, number, number, number, number][];
}

export interface MapView {
  lands: LandView[];
  settlements: SettlementView[];
  roads: RoadView[];
  rivers: RiverView[];
  mountains: MountainView[];
  forests: ForestView[];
  hills: HillView[];
  marshes: MarshView[];
  fields: FieldView[];
}

export interface KingdomRefView {
  id: string;
  name: string;
}

export interface LandRowView {
  id: string;
  name: string;
  settlementId: string | null;
  settlementName: string | null;
  kingdom: KingdomRefView | null;
  grounds: LandGroundView[];
}

export interface SettlementRowView {
  id: string;
  name: string;
  landId: string;
  landName: string;
  kingdom: KingdomRefView | null;
  isCapital: boolean;
  households: HouseholdsView;
  buildings: BuildingView[];
  stockpile: StockpileView;
  supply: SupplyView[];
  balance: BalanceView | null;
  daysTo: Record<string, number>;
}

export interface SupplyView {
  id: string;
  name: string;
  uses: number;
  householdUses: number;
  makes: number;
  potential: number;
  imports: number;
  exports: number;
}

export interface HouseholdsView {
  count: number;
  happiness: number | null;
  classes: HouseholdClassView[];
  lifestyles: HouseholdLifestyleView[];
  people: number;
  employed: number;
  goods: ResourceAmountView[];
  coins: CoinsView[];
}

export interface HouseholdClassView {
  id: string;
  name: string;
  count: number;
}

export interface HouseholdLifestyleView {
  id: string;
  name: string;
  color: string;
  happiness: number;
  count: number;
}

export interface KingdomRowView {
  id: string;
  name: string;
  capitalId: string;
  capitalName: string;
  landCount: number;
  settlementCount: number;
  treasury: CoinsView[];
}

export interface ClockView {
  year: number;
  month: number;
  monthName: string;
  day: number;
  speed: number;
  paused: boolean;
  speeds: number[];
}

export type ActionKind = "consumed" | "produced" | "rotted" | "paid" | "retailed" | "exported" | "imported" | "shipped";

export interface ActionLogEntryView {
  year: number;
  month: number;
  monthName: string;
  day: number;
  landId: string;
  kingdom: KingdomRefView | null;
  settlementId: string;
  building: string;
  kind: ActionKind;
  goods: ResourceAmountView[];
  money: CoinsView[] | null;
  town: string | null;
}

export interface PortView {
  buysAt: number;
  sellsAt: number;
  shipsADay: number;
  fullShipsADay: number;
  hold: ResourceAmountView[];
  holdLimit: number;
  landed: ResourceAmountView[];
}

export interface WagonsView {
  count: number;
  capacity: number;
  usable: number;
  out: number;
  filled: number | null;
}

export interface TownRefView {
  id: string;
  name: string;
}

export interface WagonLegView {
  from: string;
  to: string;
  loaded: number;
}

export interface WagonView {
  id: string;
  number: number;
  home: TownRefView;
  capacity: number;
  place: "home" | "out" | "back";
  town: TownRefView | null;
  day: number;
  days: number;
  cargo: ResourceAmountView[];
  legs: WagonLegView[];
}

export interface PartnerView {
  id: string;
  name: string;
  pact: boolean;
  bought: MoneyView | null;
  sold: MoneyView | null;
}

export type FlowKind = "supply" | "sale" | "export" | "overseas";

export interface FlowView {
  from: TownRefView;
  to: TownRefView;
  resource: ResourceRefView;
  how: FlowKind;
  goods: number;
  money: MoneyView | null;
}

export interface TradeView {
  kingdom: KingdomRefView;
  kingdoms: KingdomRefView[];
  partners: PartnerView[];
  flows: FlowView[];
  wagons: WagonView[];
  days: number;
}

export type RuleView =
  | { kind: "reserve"; days: number; importFrom: string[]; buyFrom: string[]; buyAt: string[] }
  | { kind: "supplyTown"; towns: string[] }
  | { kind: "sellToTown"; towns: string[] }
  | { kind: "export"; towns: string[] };

export type RuleKind = RuleView["kind"];

export interface TownChoiceView {
  id: string;
  name: string;
  kingdom: string;
  port: boolean;
}

export interface RuleChoicesView {
  ownTowns: TownChoiceView[];
  foreignTowns: TownChoiceView[];
  ports: TownChoiceView[];
}

export type TradeShortfall = "none" | "noTradingHall" | "noTowns" | "noSource" | "cantPay" | "noSurplus" | "nobodyShort" | "noPact" | "noPort" | "portFull";

export interface RuleOutcomeView {
  wanted: number;
  met: number;
  ordered: number;
  incoming: number;
  short: TradeShortfall;
  moved: number;
  money: MoneyView | null;
}

export interface TownRulesView {
  id: string;
  name: string;
  resource: ResourceRefView;
  made: number;
  used: number;
  held: number;
  needADay: number;
  reserve: number;
  trades: boolean;
  short: boolean;
  choices: RuleChoicesView;
  rules: RuleView[];
  links: boolean[][][];
  outcomes: RuleOutcomeView[];
}

export interface ResourceSummaryView {
  id: string;
  name: string;
  held: number;
  needADay: number;
  short: boolean;
}

export interface ResourceRulesView {
  kingdom: KingdomRefView;
  resource: ResourceRefView;
  kingdoms: KingdomRefView[];
  resources: ResourceSummaryView[];
  days: number;
  maxDays: number;
  towns: TownRulesView[];
}

export interface TownTradeView {
  id: string;
  name: string;
  days: number;
  maxDays: number;
  goods: TownRulesView[];
}
