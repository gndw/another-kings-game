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

/** How many times as fast as usual goods rot before it is worth a warning. */
const FAST_ROT = 1.5;
/** How much of what it can a building moved, sold, shipped or directed, from 0 to 1. */
const shareUsed = (s: BuildingStatsView | null): number => (s?.moved && s.moved.capacity > 0 ? s.moved.used / s.moved.capacity : 0);

/** The goods a market sells that the town has less than a day of. */
const nearlyOut = (settlement: SettlementRowView): SupplyView[] =>
  settlement.supply.filter((s) => s.householdUses > 0 && (settlement.stockpile.goods.find((g) => g.id === s.id)?.amount ?? 0) < s.householdUses);

/** What storehouses lose a day because they are too full, such as "4,700 wood"; empty if everything fits. */
const overflowLosses = (b: BuildingView): string => b.overflowLosses.map((g) => `${formatNumber(g.amount)} ${g.name.toLowerCase()}`).join(", ");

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

  // Turned off, nothing else matters.
  if (!b.enabled) return fine("turned off");

  // Any building: too few workers, or too little of what it consumes.
  const empty = b.staffNeeded - b.staffAssigned;
  if (empty > 0) return problem(`${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
  if (b.supplied !== null && b.supplied < 1) return problem(`only ${percent(b.supplied)} of its supplies`);

  // The yard: whether it has carts left to send.
  if (b.carts) {
    const text = `${formatNumber(b.carts.away)} of ${formatNumber(b.carts.count)} carts on the road`;
    return shareUsed(stats) >= NEARLY_ALL ? problem(`${text}, too few to send more`) : fine(text);
  }

  // The market: whether it has goods to sell, and enough workers to sell them.
  if (b.retails) {
    const bare = nearlyOut(settlement).map((g) => g.name.toLowerCase());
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
    const losses = overflowLosses(b);
    if (losses) return problem(`${percent(full)} full · losing ${losses} a day`);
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
  if (made.length > 0) return fine(`${made.join(", ")} a week`);
  // Until a whole cycle is recorded, its first batch may not be due yet.
  if (b.production?.perDays && stats.days < b.production.perDays) return fine(`next batch ${inDays(b.production.daysLeft)}`);
  return problem("nothing made");
};

/** What is wrong in a town, most pressing first; empty if all is well. */
export const settlementWarnings = (settlement: SettlementRowView, stats: BuildingStatsView[] | null, convoys: ConvoyView[]): string[] => {
  const { buildings, stockpile } = settlement;
  const warnings: string[] = [];

  // Goods that run out before the next delivery, or are low with none on the way.
  const arriving = roadTraffic(convoys, settlement.id).filter((t) => t.isArriving && !t.isExport);
  for (const { id, name, daysLeft } of storeRows(settlement, stats)) {
    if (daysLeft === null) continue;
    const next = Math.min(...arriving.filter((t) => t.goodId === id).map((t) => t.days));
    const days = `${formatNumber(daysLeft)} day${daysLeft === 1 ? "" : "s"} left`;
    if (Number.isFinite(next) && next > daysLeft) {
      warnings.push(`${name} runs out before the next delivery: ${days}, more in ${formatNumber(next)}`);
    } else if (!Number.isFinite(next) && daysLeft < FEW_DAYS) {
      warnings.push(`Low on ${name.toLowerCase()}: ${days}, none on the way`);
    }
  }

  // Without carts it can't send for anything.
  if (!buildings.some((b) => b.carts !== null)) warnings.push("No carters' yard: no carts to send to other towns");

  // Goods that neither its buildings nor trade bring in enough of. Not while its market is at its limit:
  // then the town brings in less because its people can't buy more.
  const statsOf = (b: BuildingView) => stats?.find((s) => s.kindId === b.kind.id) ?? null;
  const isAtLimit = (b: BuildingView) => (b.stewards || b.retails || b.carts !== null) && shareUsed(statsOf(b)) >= NEARLY_ALL;
  const marketAtLimit = buildings.some((b) => b.retails && isAtLimit(b));
  for (const s of settlement.supply.filter((s) => !marketAtLimit && supplyVerdict(s) === "short")) {
    warnings.push(`Short of ${s.name.toLowerCase()}: gets only ${Math.floor(((s.makes + broughtIn(s)) / s.uses) * 100)}% of what it uses`);
  }

  // Buildings held back by a lack of workers, supplies or logistics, but for those turned off.
  for (const b of buildings.filter((b) => b.enabled)) {
    const empty = b.staffNeeded - b.staffAssigned;
    if (empty > 0) warnings.push(`${b.kind.name}: ${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
    if (b.supplied !== null && b.supplied < 1) warnings.push(`${b.kind.name}: only ${Math.floor(b.supplied * 100)}% of its supplies`);
    if (b.rotSpeed !== null && b.rotSpeed >= FAST_ROT) warnings.push(`${b.kind.name}: goods rot ${b.rotSpeed.toFixed(1)} times as fast, for lack of work`);
    if (isAtLimit(b)) {
      warnings.push(`${b.kind.name}: can't ${b.retails ? "sell any more goods" : b.carts ? "send any more carts" : "direct any more carts"}`);
    }
  }

  if (stockpile.capacity > 0 && stockpile.used >= stockpile.capacity * NEARLY_ALL) {
    const losses = buildings.map(overflowLosses).filter((l) => l !== "").join(", ");
    warnings.push(`Storehouses ${Math.floor((stockpile.used / stockpile.capacity) * 100)}% full${losses ? `: losing ${losses} a day` : ""}`);
  }
  return warnings;
};
