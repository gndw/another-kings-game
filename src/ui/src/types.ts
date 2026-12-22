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
  migration: MigrationSummaryView;
}

export type MoveReason = "work" | "unhappy";

export interface MigrationSummaryView {
  days: number;
  arrived: number;
  left: number;
  leftForWork: number;
  leftUnhappy: number;
}

export interface MovedHouseholdsView {
  class: string;
  reason: MoveReason;
  households: number;
  people: number;
}

export interface MigrationGroupView {
  town: string;
  class: string;
  reason: MoveReason;
  households: number;
  people: number;
}

export interface TravelView {
  town: string;
  class: string;
  households: number;
  people: number;
  daysLeft: number;
}

export interface MigrationView {
  days: number;
  arrived: MigrationGroupView[];
  left: MigrationGroupView[];
  coming: TravelView[];
  going: TravelView[];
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

export type ActionKind = "consumed" | "produced" | "rotted" | "paid" | "retailed" | "exported" | "imported" | "shipped" | "left" | "arrived";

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
  moved: MovedHouseholdsView | null;
}

export interface PortView {
  buysAt: number;
  sellsAt: number;
  shipsADay: number;
  fullShipsADay: number;
  hold: ResourceAmountView[];
  holdLimit: number;
}

export interface WagonsView {
  count: number;
  capacity: number;
  usable: number;
  routes: number;
}

export interface TownRefView {
  id: string;
  name: string;
}

export interface RouteView {
  id: string;
  resource: ResourceRefView;
  kind: AgreementKind;
  from: TownRefView;
  to: TownRefView;
  deal: DealView;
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
  routes: RouteView[];
  days: number;
}

export type TradeLinkRef = { kind: "town"; town: string } | { kind: "port"; town: string };

export type StockKeep = { kind: "days"; days: number } | { kind: "amount"; amount: number };

export type LocalUseRef = { kind: "households" } | { kind: "building"; building: string };

export interface StockBlockPlan {
  keep: StockKeep;
  imports: TradeLinkRef[];
  exports: TradeLinkRef[];
  uses: LocalUseRef[];
}

export interface StockPlan {
  blocks: StockBlockPlan[];
  shared: TradeLinkRef[];
  sharedUses: LocalUseRef[];
}

export interface LocalUseView {
  local: LocalUseRef;
  name: string;
  count: number;
  used: number;
  needADay: number;
  today: number;
}

export interface TownChoiceView {
  id: string;
  name: string;
  kingdom: string;
  own: boolean;
  port: boolean;
}

export type TradeShortfall = "none" | "noTradingHall" | "waiting" | "noPact" | "noRoute" | "noSurplus" | "notShort" | "cantPay" | "noPort" | "portFull" | "noCarts";

export type AgreementKind = "town" | "portSale" | "portPurchase";

export interface CartsView {
  from: number;
  to: number;
}

export type AgreementMode = { kind: "auto"; refill: number; hold: number } | { kind: "fixed"; daily: number };

export type AgreementState = { kind: "idle" } | { kind: "refilling"; days: number } | { kind: "holding" } | { kind: "above" } | { kind: "covered" } | { kind: "selling" };

export interface DealView {
  mode: AgreementMode;
  state: AgreementState;
  wanted: number;
  need: number;
  carts: CartsView;
  carries: number;
}

export interface YardView {
  town: TownRefView;
  hasYard: boolean;
  carts: number;
  carters: number;
  cartersNeeded: number;
}

export interface AgreementView {
  resource: ResourceRefView;
  kind: AgreementKind;
  from: TownRefView;
  to: TownRefView;
  exists: boolean;
  roadDays: number | null;
  capacity: number;
  mode: AgreementMode;
  deal: DealView | null;
  refillSpeeds: number[];
  holdLevels: number[];
  taperDays: number;
  needADay: number;
  held: number;
  targets: number[];
  spare: number;
  intoBlocks: StockKeep[];
  intoBlock: number | null;
  fromBlocks: StockKeep[];
  fromBlock: number | null;
  yards: YardView[];
}

export interface AgreementRequest {
  resource: string;
  kind: AgreementKind;
  from: string;
  to: string;
  intoBlock?: number;
  fromBlock?: number | null;
}

export interface AgreementPlan {
  resource: string;
  kind: AgreementKind;
  from: string;
  to: string;
  intoBlock: number | null;
  fromBlock: number | null;
  mode: AgreementMode;
}

export interface TheirStockView {
  block: number | null;
  keep: StockKeep | null;
  size: number;
  fill: number;
}

export interface DeliveryView {
  roadDays: number | null;
  atQuay: number;
}

export interface TradeLinkView {
  kind: "town" | "port";
  town: TownChoiceView;
  today: number;
  moved: number;
  money: MoneyView | null;
  short: TradeShortfall;
  delivery: DeliveryView;
  theirs: TheirStockView | null;
  carted: boolean;
  deal: DealView | null;
}

export interface FlowLineView {
  name: string;
  count: number;
  amount: number;
  harvestIn: number | null;
  harvesting: boolean;
}

export interface StockBlockView {
  size: number;
  fill: number;
  wanted: number;
  ordered: number;
  imports: TradeLinkView[];
  exports: TradeLinkView[];
  uses: LocalUseView[];
}

export interface StockTabView {
  id: string;
  name: string;
  short: boolean;
}

export interface TownStockView {
  id: string;
  name: string;
  kingdom: KingdomRefView | null;
  resource: ResourceRefView;
  resources: StockTabView[];
  days: number;
  maxDays: number;
  capacity: number;
  others: number;
  held: number;
  needADay: number;
  made: number;
  used: number;
  spoiled: number;
  imported: number;
  exported: number;
  sources: FlowLineView[];
  trades: boolean;
  plan: StockPlan;
  blocks: StockBlockView[];
  shared: number;
  sharedExports: TradeLinkView[];
  sharedUses: LocalUseView[];
  offers: TownChoiceView[];
  asks: TownChoiceView[];
  towns: TownChoiceView[];
  ports: TownChoiceView[];
}
