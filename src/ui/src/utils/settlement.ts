import type { BuildingStatsView, BuildingView, SettlementRowView, SupplyView } from "@/types";
import { formatNumber } from "./format";

/** A lifestyle that lets one work less well than this is worth a warning. */
const POOR_LIFESTYLE = 0.5;
/** How full storehouses are, or how much of its logistics an office or market uses, before it is worth a warning. */
const NEARLY_ALL = 0.95;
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

/** What is wrong in a town, most pressing first; empty if all is well. */
export const settlementWarnings = (settlement: SettlementRowView, stats: BuildingStatsView[] | null): string[] => {
  const { households, buildings, stockpile } = settlement;
  const warnings: string[] = [];

  // Goods below half the reserve, until it is full again.
  const stores = storeRows(settlement, stats);
  for (const d of buildings.flatMap((b) => b.demands)) {
    const days = stores.find((r) => r.id === d.id)?.daysLeft ?? 0;
    warnings.push(`Low on ${d.name.toLowerCase()}: ${formatNumber(days)} day${days === 1 ? "" : "s"} left, wants ${formatNumber(d.amount)} more`);
  }

  // Whether an office or market moves, or sells, all it can.
  const isAtLimit = (b: BuildingView) => {
    const moved = stats?.find((s) => s.kindId === b.kind.id)?.moved;
    return (b.administers || b.stewards || b.retails) && !!moved && moved.capacity > 0 && moved.used >= moved.capacity * NEARLY_ALL;
  };

  // Goods that neither its buildings nor trade bring in enough of. Not while its market is at its limit:
  // then the town brings in less because its people can't buy more.
  const marketAtLimit = buildings.some((b) => b.retails && isAtLimit(b));
  for (const s of settlement.supply.filter((s) => !marketAtLimit && supplyVerdict(s) === "short")) {
    warnings.push(`Short of ${s.name.toLowerCase()}: gets only ${Math.floor(((s.makes + broughtIn(s)) / s.uses) * 100)}% of what it uses`);
  }

  // Households that can barely live, or have no work.
  for (const l of households.lifestyles.filter((l) => l.efficiency < POOR_LIFESTYLE)) {
    warnings.push(`${formatNumber(l.count)} household${l.count === 1 ? " lives" : "s live"} ${l.name.toLowerCase()}`);
  }
  const jobless = households.count - households.employed;
  if (jobless > 0) warnings.push(`${formatNumber(jobless)} household${jobless === 1 ? "" : "s"} without a job`);

  // Buildings held back by a lack of workers, supplies or logistics.
  for (const b of buildings) {
    const empty = b.staffNeeded - b.staffAssigned;
    if (empty > 0) warnings.push(`${b.kind.name}: ${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
    if (b.supplied !== null && b.supplied < 1) warnings.push(`${b.kind.name}: only ${Math.floor(b.supplied * 100)}% of its supplies`);
    if (isAtLimit(b)) {
      warnings.push(`${b.kind.name}: can't ${b.retails ? "sell" : "move"} any more goods`);
    }
  }

  if (stockpile.capacity > 0 && stockpile.used >= stockpile.capacity * NEARLY_ALL) {
    warnings.push(`Storehouses ${Math.floor((stockpile.used / stockpile.capacity) * 100)}% full`);
  }
  return warnings;
};
