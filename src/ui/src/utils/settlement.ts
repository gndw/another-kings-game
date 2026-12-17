import type { AgreementView, BuildingStatsView, BuildingView, ResourceAmountView, SettlementRowView, SupplyView, WorkersView } from "@/types";
import { formatNumber } from "./format";
import { isBehind, shortfallText } from "./trade";

const NEARLY_ALL = 0.95;
const FEW_DAYS = 15;
const ENOUGH = 0.9;

export type SupplyVerdict = "enough" | "short";

export const supplyHas = (s: SupplyView): number => s.makes + s.imports - s.exports;

export const supplyVerdict = (s: SupplyView): SupplyVerdict => (supplyHas(s) >= s.uses * ENOUGH ? "enough" : "short");

export interface StoreRow {
  id: string;
  name: string;
  amount: number;
  change: number;
  daysLeft: number | null;
}

export const storeRows = (settlement: SettlementRowView, stats: BuildingStatsView[] | null): StoreRow[] => {
  const changes = (stats ?? []).flatMap((s) => s.stockChange ?? []);
  const missing = settlement.supply.filter((n) => n.uses > 0 && !settlement.stockpile.goods.some((g) => g.id === n.id)).map((n) => ({ ...n, amount: 0 }));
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

export const townDemands = (settlement: SettlementRowView): ResourceAmountView[] =>
  settlement.supply.filter((s) => supplyVerdict(s) === "short").map((s) => ({ id: s.id, name: s.name, amount: s.uses - supplyHas(s) }));

export const townSurplus = (settlement: SettlementRowView): ResourceAmountView[] =>
  settlement.supply.filter((s) => supplyHas(s) > s.uses).map((s) => ({ id: s.id, name: s.name, amount: supplyHas(s) - s.uses }));

export interface TradeGood extends ResourceAmountView {
  towns: { id: string; name: string; amount: number; daysAway: number | null; foreignKingdom: string | null }[];
  port: TradePort | null;
}

export interface TradePort {
  townId: string;
  townName: string;
  daysAway: number | null;
  buysAt: number;
}

export const nearestPort = (home: SettlementRowView, settlements: SettlementRowView[]): TradePort | null => {
  const ports = settlements.flatMap((s) => s.buildings.flatMap((b) => (b.port ? [{ townId: s.id, townName: s.name, daysAway: s.id === home.id ? 0 : (home.daysTo[s.id] ?? null), buysAt: b.port.buysAt }] : [])));
  return ports.sort((x, y) => (x.daysAway ?? Infinity) - (y.daysAway ?? Infinity))[0] ?? null;
};

const withTowns = (goods: ResourceAmountView[], home: SettlementRowView, settlements: SettlementRowView[], goodsOf: (s: SettlementRowView) => ResourceAmountView[]): TradeGood[] => {
  const others = settlements.filter((s) => s.id !== home.id).map((s) => ({
    id: s.id,
    name: s.name,
    daysAway: home.daysTo[s.id] ?? null,
    foreignKingdom: s.kingdom?.id === home.kingdom?.id ? null : (s.kingdom?.name ?? "Unclaimed"),
    goods: goodsOf(s),
  }));
  return goods.map((g) => ({
    ...g,
    port: null,
    towns: others
      .flatMap(({ goods, ...town }) => goods.filter((o) => o.id === g.id).map((o) => ({ ...town, amount: o.amount })))
      .sort((x, y) => (x.daysAway ?? Infinity) - (y.daysAway ?? Infinity) || y.amount - x.amount),
  }));
};

export const tradeSurplus = (home: SettlementRowView, settlements: SettlementRowView[]): TradeGood[] => {
  const port = nearestPort(home, settlements);
  return withTowns(townSurplus(home), home, settlements, townDemands).map((g) => ({ ...g, port }));
};

export const tradeDemand = (home: SettlementRowView, settlements: SettlementRowView[]): TradeGood[] => withTowns(townDemands(home), home, settlements, townSurplus);

const FAST_ROT = 1.5;
const shareUsed = (s: BuildingStatsView | null): number => (s?.moved && s.moved.capacity > 0 ? s.moved.used / s.moved.capacity : 0);

const nearlyOut = (settlement: SettlementRowView): SupplyView[] =>
  settlement.supply.filter((s) => s.householdUses > 0 && (settlement.stockpile.goods.find((g) => g.id === s.id)?.amount ?? 0) < s.householdUses);

const overflowLosses = (b: BuildingView): string => b.overflowLosses.map((g) => `${formatNumber(g.amount)} ${g.name.toLowerCase()}`).join(", ");

export interface BuildingStatus {
  text: string;
  isProblem: boolean;
}

export const subBuildingsOf = (b: BuildingView, buildings: BuildingView[]): BuildingView[] => buildings.filter((c) => c.managedBy === b.kind.id);

export const statsOf = (b: BuildingView, stats: BuildingStatsView[] | null): BuildingStatsView | null => stats?.find((s) => s.kindId === b.kind.id) ?? null;

export const efficiencyOf = (b: BuildingView, buildings: BuildingView[], stats: BuildingStatsView[] | null): number | null => {
  if (!b.enabled) return null;
  const subs = subBuildingsOf(b, buildings).filter((c) => c.enabled);
  if (subs.length === 0) return statsOf(b, stats)?.efficiency ?? null;
  let total = 0;
  let weight = 0;
  for (const c of subs) {
    const efficiency = statsOf(c, stats)?.efficiency ?? null;
    if (efficiency === null) continue;
    total += efficiency * c.count;
    weight += c.count;
  }
  return weight > 0 ? total / weight : null;
};

export interface Staff {
  assigned: number;
  needed: number;
  workers: WorkersView[];
}

export const staffOf = (b: BuildingView, buildings: BuildingView[]): Staff => {
  const parts = [b, ...subBuildingsOf(b, buildings)];
  const workers = new Map<string, WorkersView>();
  for (const w of parts.flatMap((part) => part.workers)) {
    const seen = workers.get(w.id);
    workers.set(w.id, seen ? { ...seen, count: seen.count + w.count, assigned: seen.assigned + w.assigned } : { ...w });
  }
  return {
    assigned: parts.reduce((n, part) => n + part.staffAssigned, 0),
    needed: parts.reduce((n, part) => n + part.staffNeeded, 0),
    workers: [...workers.values()],
  };
};

export const buildingStatus = (b: BuildingView, settlement: SettlementRowView, allStats: BuildingStatsView[] | null): BuildingStatus => {
  const stats = statsOf(b, allStats);
  const problem = (text: string): BuildingStatus => ({ text, isProblem: true });
  const fine = (text: string): BuildingStatus => ({ text, isProblem: false });
  const percent = (share: number) => `${Math.floor(share * 100)}%`;
  const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

  if (!b.enabled) return fine("turned off");

  const empty = b.staffNeeded - b.staffAssigned;
  if (empty > 0) return problem(`${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
  if (b.supplied !== null && b.supplied < 1) return problem(`only ${percent(b.supplied)} of its supplies`);

  const subs = subBuildingsOf(b, settlement.buildings);
  if (subs.length > 0) {
    const statuses = subs.map((c) => buildingStatus(c, settlement, allStats));
    return statuses.find((st) => st.isProblem) ?? statuses[0];
  }

  if (b.retails) {
    const bare = nearlyOut(settlement).map((g) => g.name.toLowerCase());
    if (bare.length > 0) return problem(`nearly out of ${bare.join(" and ")}`);
    if (shareUsed(stats) >= NEARLY_ALL) return problem("too few sellers");
    return fine(`well stocked · sellers ${percent(shareUsed(stats))} busy`);
  }

  if (b.wagons) {
    const { count, usable, out, filled } = b.wagons;
    if (usable < count) return problem(`carters for only ${formatNumber(usable)} of ${formatNumber(count)} wagons`);
    return fine(`${formatNumber(out)} of ${formatNumber(count)} wagons on the road${filled === null ? "" : ` · ${percent(filled)} full`}`);
  }

  if (b.port) {
    const held = b.port.hold.reduce((n, g) => n + g.amount, 0);
    if (b.port.holdLimit > 0 && held >= b.port.holdLimit) return problem("hold full: exports wait");
    return fine(`quays ${percent(shareUsed(stats))} busy · ${formatNumber(held)} waiting to ship`);
  }

  if (b.trades) return fine(`short of ${townDemands(settlement).map((d) => d.name.toLowerCase()).join(" and ") || "nothing"}`);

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

  if (b.production && b.production.perDays === null) {
    if (b.production.ready === 0) return fine(`sows ${inDays(b.production.daysLeft)}`);
    if (b.production.harvestDaysLeft === null) return fine(`harvest ${inDays(b.production.daysLeft)}`);
  }
  const week = (aDay: { name: string; amount: number }[]) =>
    aDay.map((g) => ({ name: g.name, amount: Math.round(g.amount * 7) })).filter((g) => g.amount > 0).map((g) => `+${formatNumber(g.amount)} ${g.name.toLowerCase()}`).join(", ");
  if (b.production?.perDays) {
    const pace = week(b.production.pace);
    return pace ? fine(`${pace} a week`) : problem("nothing made");
  }
  if (!stats || stats.days === 0) return fine("");
  const made = week(stats.produced.map((g) => ({ ...g, amount: g.amount / stats.days })));
  return made ? fine(`${made} a week`) : problem("nothing made");
};

export const settlementWarnings = (settlement: SettlementRowView, stats: BuildingStatsView[] | null, agreements: AgreementView[] = []): string[] => {
  const { buildings, stockpile } = settlement;
  const warnings: string[] = [];

  for (const { name, daysLeft } of storeRows(settlement, stats)) {
    if (daysLeft === null || daysLeft >= FEW_DAYS) continue;
    warnings.push(`Low on ${name.toLowerCase()}: ${formatNumber(daysLeft)} day${daysLeft === 1 ? "" : "s"} left`);
  }

  const isAtLimit = (b: BuildingView) => b.retails && shareUsed(statsOf(b, stats)) >= NEARLY_ALL;
  const nameOf = (b: BuildingView) => buildings.find((p) => p.kind.id === b.managedBy)?.kind.name ?? b.kind.name;
  for (const s of settlement.supply.filter((s) => supplyVerdict(s) === "short")) {
    const trade = s.imports > 0 || s.exports > 0 ? " with its agreements" : "";
    warnings.push(`Short of ${s.name.toLowerCase()}: has only ${Math.floor((Math.max(0, supplyHas(s)) / s.uses) * 100)}% of what it uses${trade}`);
  }

  for (const a of agreements.filter((a) => a.to.id === settlement.id && !a.export && isBehind(a))) {
    warnings.push(`${a.resource.name} from ${a.from.name} behind: ${shortfallText(a)}`);
  }

  for (const b of buildings.filter((b) => b.enabled)) {
    const empty = b.staffNeeded - b.staffAssigned;
    if (empty > 0) warnings.push(`${nameOf(b)}: ${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
    if (b.supplied !== null && b.supplied < 1) warnings.push(`${nameOf(b)}: only ${Math.floor(b.supplied * 100)}% of its supplies`);
    if (b.rotSpeed !== null && b.rotSpeed >= FAST_ROT) warnings.push(`${nameOf(b)}: goods rot ${b.rotSpeed.toFixed(1)} times as fast, for lack of work`);
    if (isAtLimit(b)) warnings.push(`${nameOf(b)}: can't sell any more goods`);
  }

  const losses = buildings.map(overflowLosses).filter((l) => l !== "").join(", ");
  if (stockpile.capacity > 0 && (losses || stockpile.used >= stockpile.capacity * NEARLY_ALL)) {
    warnings.push(`Storehouses ${Math.floor((stockpile.used / stockpile.capacity) * 100)}% full${losses ? `: losing ${losses} a day` : ""}`);
  }
  return warnings;
};
