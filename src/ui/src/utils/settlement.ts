import type { BuildingStatsView, BuildingView, ConvoyView, SettlementRowView, SupplyView } from "@/types";
import { roadTraffic } from "./convoys";
import { formatNumber } from "./format";

/** How full storehouses are, or how much of what it can an office or market handles, before it is worth a warning. */
const NEARLY_ALL = 0.95;
/** Fewer days left of a good than this, with none on the way, is worth a warning. */
const FEW_DAYS = 15;
/** How much of what it uses a town must get, all together, not to be short of it. */
const ENOUGH = 0.9;

/** What a town gets of a good from anywhere else, a day. */
export const broughtIn = (s: SupplyView): number => s.fromKingdom + s.fromAbroad + s.fromOverseas;

export type SupplyVerdict = "makes enough" | "relies on kingdom" | "relies on trade" | "too early to tell" | "short";

/** Whether a town makes what it uses of a good, gets the rest from its kingdom's other towns or only with trade beyond it, or goes short. */
export const supplyVerdict = (s: SupplyView): SupplyVerdict => {
  if (s.makes >= s.uses) return "makes enough";
  const enough = s.uses * ENOUGH;
  if (s.makes >= enough && broughtIn(s) === 0) return "makes enough";
  if (s.makes + s.fromKingdom >= enough) return "relies on kingdom";
  if (s.makes + broughtIn(s) >= enough) return "relies on trade";
  return s.isFullYear ? "short" : "too early to tell";
};

/** One resource in a town's storehouses. */
export interface StoreRow {
  id: string;
  name: string;
  amount: number;
  /** How much more (or less) there is than at the start of the time range. */
  change: number;
  /** How many days the town can live on it, if none came in; null if it uses none. */
  daysLeft: number | null;
}

/** What a town holds, and what it needs but has none of. */
export const storeRows = (settlement: SettlementRowView, stats: BuildingStatsView[] | null): StoreRow[] => {
  const changes = (stats ?? []).flatMap((s) => s.stockChange ?? []);
  const missing = settlement.supply.filter((n) => !settlement.stockpile.goods.some((g) => g.id === n.id)).map((n) => ({ ...n, amount: 0 }));
  return [...settlement.stockpile.goods, ...missing].map(({ id, name, amount }) => {
    const need = settlement.supply.find((n) => n.id === id)?.uses ?? 0;
    return {
      id,
      name,
      amount,
      change: changes.filter((c) => c.id === id).reduce((sum, c) => sum + c.change, 0),
      daysLeft: need > 0 ? Math.floor(amount / need) : null,
    };
  });
};

/** Clearing what waits at a building that works all year may take this many days before it is worth a warning. */
const SLOW_TO_CLEAR = 30;
/** The same for a harvest, until the next one starts to grow ripe. */
const SLOW_TO_CLEAR_HARVEST = 240;
/** How many times as fast as usual goods rot before it is worth a warning. */
const FAST_ROT = 1.5;
/** How empty the market's shelves are of a good before it is worth a warning. */
const NEARLY_BARE = 0.25;

/** Goods at the building that made them, waiting for a cart. */
export interface WaitingGoods {
  key: string;
  building: string;
  goodId: string;
  good: string;
  amount: number;
  /** How long the carts need to clear everything that waits, if no more is made; null if it waits for room in the storehouses instead. */
  days: number | null;
  /** Whether that is longer than it should take. */
  isSlow: boolean;
}

/** How a town's goods get around. */
export interface Cartage {
  count: number;
  /** How many of them day labourers drive, hired for a while. */
  hired: number;
  /** How many are on the road to other towns and back. */
  away: number;
  idle: number;
  /** How many carts each errand took today; only those that took any. */
  errands: { name: string; carts: number }[];
  waiting: WaitingGoods[];
  /** The goods on the market's shelves; null without a market. */
  shelves: { used: number; capacity: number } | null;
}

/** What a town's carts did today and what still waits for them; null if it has none. */
export const cartage = (settlement: SettlementRowView): Cartage | null => {
  const carts = settlement.buildings.find((b) => b.carts !== null)?.carts;
  if (!carts) return null;

  // Whole carts for each errand, as long as there are any; the rest are idle.
  const perCart = carts.perCart;
  let idle = Math.max(carts.count - carts.away, 0);
  const errands = [
    { name: "to market", goods: carts.market },
    { name: "supplies", goods: carts.supplies },
    { name: "collecting", goods: carts.collecting },
  ].map((e) => {
    const took = perCart > 0 ? Math.min(Math.ceil(e.goods / perCart), idle) : 0;
    idle -= took;
    return { name: e.name, carts: took };
  });
  const used = carts.market + carts.supplies + carts.collecting;

  // With carts to spare, what still waits has no room in the storehouses.
  const isBusy = used >= carts.capacity * NEARLY_ALL;
  const producers = settlement.buildings.filter((b) => b.production !== null);
  const piles = producers.flatMap((b) => b.internalStorage.filter((s) => s.amount > 0 && b.kind.produces.some((p) => p.id === s.id)).map((s) => ({ b, s })));
  const all = piles.reduce((sum, { s }) => sum + s.amount, 0);
  const collects = carts.capacity - carts.market - carts.supplies;
  const days = collects > 0 ? Math.ceil(all / collects) : Infinity;
  const waiting = piles.map(({ b, s }) => {
    const isHarvest = b.production?.perDays === null;
    return {
      key: `${b.kind.id} ${s.id}`,
      building: b.kind.name,
      goodId: s.id,
      good: s.name,
      amount: s.amount,
      days: isBusy ? days : null,
      isSlow: isBusy && days > (isHarvest ? SLOW_TO_CLEAR_HARVEST : SLOW_TO_CLEAR),
    };
  });

  const shelves = settlement.buildings.find((b) => b.retails)?.internalStorage;
  return {
    count: carts.count,
    hired: carts.extraFilled,
    away: carts.away,
    idle,
    errands: errands.filter((e) => e.carts > 0),
    waiting,
    shelves: shelves ? { used: shelves.reduce((sum, s) => sum + s.amount, 0), capacity: shelves.reduce((sum, s) => sum + s.capacity, 0) } : null,
  };
};

/** How much of what it can a building moved, sold, shipped or directed, from 0 to 1. */
const shareUsed = (s: BuildingStatsView | null): number => (s?.moved && s.moved.capacity > 0 ? s.moved.used / s.moved.capacity : 0);

/** The goods a market is nearly out of. */
const bareShelves = (market: BuildingView) => market.internalStorage.filter((g) => g.amount < g.capacity * NEARLY_BARE);

/** What to notice about a building, and whether something is wrong with it. */
export interface BuildingStatus {
  text: string;
  isProblem: boolean;
}

/** The one thing about a building that matters most: what holds it back, or else how it is doing at what its kind does. `stats` covers the last days. */
export const buildingStatus = (b: BuildingView, settlement: SettlementRowView, stats: BuildingStatsView | null): BuildingStatus => {
  const problem = (text: string): BuildingStatus => ({ text, isProblem: true });
  const fine = (text: string): BuildingStatus => ({ text, isProblem: false });
  const percent = (share: number) => `${Math.floor(share * 100)}%`;
  const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

  // Any building: too few workers, or too little of what it consumes.
  const empty = b.staffNeeded - b.staffAssigned;
  if (empty > 0) return problem(`${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
  if (b.supplied !== null && b.supplied < 1) return problem(`only ${percent(b.supplied)} of its supplies`);

  const carts = cartage(settlement);

  // The yard: whether it has the carts to collect everything. A harvest takes a while; that is no problem unless it takes too long.
  if (b.carts && carts) {
    const [most] = carts.waiting.filter((w) => w.days !== null).sort((x, y) => Number(y.isSlow) - Number(x.isSlow) || y.amount - x.amount);
    if (!most) return fine(`enough carts · ${formatNumber(carts.idle)} of ${formatNumber(carts.count)} idle`);
    const what = `${formatNumber(most.amount)} ${most.good.toLowerCase()} waiting`;
    const text = most.days !== null && Number.isFinite(most.days) ? `${what}, ${formatNumber(most.days)} day${most.days === 1 ? "" : "s"} to clear` : what;
    return most.isSlow ? problem(text) : fine(text);
  }

  // A building whose output finds no room in the storehouses, though there are carts for it.
  const stuck = carts?.waiting.find((w) => w.days === null && w.building === b.kind.name);
  if (stuck) return problem(`no room in stores for ${formatNumber(stuck.amount)} ${stuck.good.toLowerCase()}`);

  // The market: whether it has goods to sell, and enough workers to sell them.
  if (b.retails) {
    const bare = bareShelves(b).map((g) => g.name.toLowerCase());
    if (bare.length > 0) return problem(`nearly out of ${bare.join(" and ")}`);
    if (shareUsed(stats) >= NEARLY_ALL) return problem("too few sellers");
    return fine(`well stocked · sellers ${percent(shareUsed(stats))} busy`);
  }

  // The steward's office and ports: how much more they can take on.
  if (b.directs) {
    const text = `directs ${formatNumber(b.directs.used)} of ${formatNumber(b.directs.capacity)} carts`;
    return b.directs.used >= b.directs.capacity * NEARLY_ALL ? problem(`${text}, no more`) : fine(text);
  }
  if (b.market) {
    return shareUsed(stats) >= NEARLY_ALL ? problem("no cargo room left") : fine(`${percent(shareUsed(stats))} of cargo room used`);
  }

  // Storehouses: whether there is room, whether goods keep, and what runs out first.
  if (b.stockpile) {
    const full = b.stockpile.capacity > 0 ? b.stockpile.used / b.stockpile.capacity : 0;
    if (b.rotSpeed !== null && b.rotSpeed >= FAST_ROT) return problem(`goods rot ${b.rotSpeed.toFixed(1)} times as fast`);
    if (full >= NEARLY_ALL) return problem(`${percent(full)} full`);
    const [first] = storeRows(settlement, null).flatMap((r) => (r.daysLeft === null ? [] : [{ name: r.name.toLowerCase(), days: r.daysLeft }])).sort((x, y) => x.days - y.days);
    if (!first) return fine(`${percent(full)} full`);
    const text = `${percent(full)} full · ${first.name} for ${formatNumber(first.days)} day${first.days === 1 ? "" : "s"}`;
    return first.days < FEW_DAYS ? problem(text) : fine(text);
  }

  // The rest make something: when the crop comes in, or how much they make in a week.
  if (b.production && b.production.perDays === null) {
    if (b.production.ready === 0) return fine(`sows ${inDays(b.production.daysLeft)}`);
    if (b.production.harvestDaysLeft === null) return fine(`harvest ${inDays(b.production.daysLeft)}`);
  }
  if (!stats || stats.days === 0) return fine("");
  const made = stats.produced.map((g) => `+${formatNumber(Math.round((g.amount * 7) / stats.days))} ${g.name.toLowerCase()}`);
  return made.length > 0 ? fine(`${made.join(", ")} a week`) : problem("nothing made");
};

/** What is wrong in a town, most pressing first; empty if all is well. */
export const settlementWarnings = (settlement: SettlementRowView, stats: BuildingStatsView[] | null, convoys: ConvoyView[]): string[] => {
  const { buildings, stockpile } = settlement;
  const warnings: string[] = [];

  // Goods that run out before the next delivery, or are low with none on the way.
  const arriving = roadTraffic(convoys, settlement.id).filter((t) => t.isArriving && !t.isExport);
  const low: string[] = [];
  for (const { id, name, daysLeft } of storeRows(settlement, stats)) {
    if (daysLeft === null) continue;
    const next = Math.min(...arriving.filter((t) => t.goodId === id).map((t) => t.days));
    const days = `${formatNumber(daysLeft)} day${daysLeft === 1 ? "" : "s"} left`;
    if (Number.isFinite(next) && next > daysLeft) {
      low.push(id);
      warnings.push(`${name} runs out before the next delivery: ${days}, more in ${formatNumber(next)}`);
    } else if (!Number.isFinite(next) && daysLeft < FEW_DAYS) {
      low.push(id);
      warnings.push(`Low on ${name.toLowerCase()}: ${days}, none on the way`);
    }
  }

  // Goods the town has, but too few carts to bring where they are needed.
  const carts = cartage(settlement);
  if (carts === null) warnings.push("No carters' yard: nothing moves in town");
  for (const w of carts?.waiting ?? []) {
    if (w.days !== null && (w.isSlow || low.includes(w.goodId))) {
      const days = Number.isFinite(w.days) ? `, ${formatNumber(w.days)} days to clear` : "";
      warnings.push(`Not enough carts: ${formatNumber(w.amount)} ${w.good.toLowerCase()} waiting${days}`);
    }
  }
  for (const shelf of buildings.filter((b) => b.retails).flatMap(bareShelves)) {
    if (stockpile.goods.some((g) => g.id === shelf.id)) {
      warnings.push(`Market nearly out of ${shelf.name.toLowerCase()}: not enough carts to bring more`);
    }
  }

  // Goods that neither its buildings nor trade bring in enough of. Not while its market is at its limit:
  // then the town brings in less because its people can't buy more.
  const statsOf = (b: BuildingView) => stats?.find((s) => s.kindId === b.kind.id) ?? null;
  const isAtLimit = (b: BuildingView) => (b.stewards || b.retails) && shareUsed(statsOf(b)) >= NEARLY_ALL;
  const marketAtLimit = buildings.some((b) => b.retails && isAtLimit(b));
  for (const s of settlement.supply.filter((s) => !marketAtLimit && supplyVerdict(s) === "short")) {
    warnings.push(`Short of ${s.name.toLowerCase()}: gets only ${Math.floor(((s.makes + broughtIn(s)) / s.uses) * 100)}% of what it uses`);
  }

  // Buildings held back by a lack of workers, supplies or logistics.
  for (const b of buildings) {
    const empty = b.staffNeeded - b.staffAssigned;
    if (empty > 0) warnings.push(`${b.kind.name}: ${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
    if (b.supplied !== null && b.supplied < 1) warnings.push(`${b.kind.name}: only ${Math.floor(b.supplied * 100)}% of its supplies`);
    if (b.rotSpeed !== null && b.rotSpeed >= FAST_ROT) warnings.push(`${b.kind.name}: goods rot ${b.rotSpeed.toFixed(1)} times as fast, for lack of work`);
    const unfilled = b.carts ? b.carts.extraOpen - b.carts.extraFilled : 0;
    if (unfilled > 0) warnings.push(`${b.kind.name}: ${formatNumber(unfilled)} extra job${unfilled === 1 ? "" : "s"}, nobody free to take them`);
    if (isAtLimit(b)) {
      warnings.push(`${b.kind.name}: can't ${b.retails ? "sell any more goods" : "direct any more carts"}`);
    }
  }

  if (stockpile.capacity > 0 && stockpile.used >= stockpile.capacity * NEARLY_ALL) {
    warnings.push(`Storehouses ${Math.floor((stockpile.used / stockpile.capacity) * 100)}% full`);
  }
  return warnings;
};
