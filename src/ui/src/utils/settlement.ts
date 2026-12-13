import type { BuildingStatsView, BuildingView, ConvoyView, SettlementRowView, SupplyView } from "@/types";
import { roadTraffic } from "./convoys";
import { formatNumber } from "./format";

/** A lifestyle that lets one work less well than this is worth a warning. */
const POOR_LIFESTYLE = 0.5;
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

/** What is wrong in a town, most pressing first; empty if all is well. */
export const settlementWarnings = (settlement: SettlementRowView, stats: BuildingStatsView[] | null, convoys: ConvoyView[]): string[] => {
  const { households, buildings, stockpile } = settlement;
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
  for (const shelf of buildings.filter((b) => b.retails).flatMap((b) => b.internalStorage)) {
    const isInStore = stockpile.goods.some((g) => g.id === shelf.id);
    if (isInStore && shelf.amount < shelf.capacity * NEARLY_BARE) {
      warnings.push(`Market nearly out of ${shelf.name.toLowerCase()}: not enough carts to bring more`);
    }
  }

  // Whether the steward's office directs, or the market sells, all it can.
  const isAtLimit = (b: BuildingView) => {
    const moved = stats?.find((s) => s.kindId === b.kind.id)?.moved;
    return (b.stewards || b.retails) && !!moved && moved.capacity > 0 && moved.used >= moved.capacity * NEARLY_ALL;
  };

  // Goods that neither its buildings nor trade bring in enough of. Not while its market is at its limit:
  // then the town brings in less because its people can't buy more.
  const marketAtLimit = buildings.some((b) => b.retails && isAtLimit(b));
  for (const s of settlement.supply.filter((s) => !marketAtLimit && supplyVerdict(s) === "short")) {
    warnings.push(`Short of ${s.name.toLowerCase()}: gets only ${Math.floor(((s.makes + broughtIn(s)) / s.uses) * 100)}% of what it uses`);
  }

  // Households that can barely live. A few without a job are nothing to worry about: they live on relief, and
  // take the extra jobs there are for a while.
  for (const l of households.lifestyles.filter((l) => l.efficiency < POOR_LIFESTYLE)) {
    warnings.push(`${formatNumber(l.count)} household${l.count === 1 ? " lives" : "s live"} ${l.name.toLowerCase()}`);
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
