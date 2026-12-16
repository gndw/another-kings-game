import type { AgreementView, BuildingStatsView, BuildingView, ResourceAmountView, SettlementRowView, SupplyView } from "@/types";
import { formatNumber } from "./format";
import { isBehind, shortfallText } from "./trade";

/** How full storehouses are, or how much of what it can a market sells, before it is worth a warning. */
const NEARLY_ALL = 0.95;
/** Fewer days left of a good than this is worth a warning. */
const FEW_DAYS = 15;
/** How much of what it uses of a good a town must make not to be short of it. */
const ENOUGH = 0.9;

export type SupplyVerdict = "enough" | "short";

/** What a town has of a good a day with its agreements: what it makes, and what other towns are agreed to send it, less what it is agreed to send them. */
export const supplyHas = (s: SupplyView): number => s.makes + s.imports - s.exports;

/** Whether a town has what it uses of a good, from its buildings and its agreements. */
export const supplyVerdict = (s: SupplyView): SupplyVerdict => (supplyHas(s) >= s.uses * ENOUGH ? "enough" : "short");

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

/** What a town is short of, the same goods as its supply says: how much more it uses a day than it makes and is agreed to get. */
export const townDemands = (settlement: SettlementRowView): ResourceAmountView[] =>
  settlement.supply.filter((s) => supplyVerdict(s) === "short").map((s) => ({ id: s.id, name: s.name, amount: s.uses - supplyHas(s) }));

/** A town's surplus, what it could still export: how much more it makes a day, with its agreements, than it uses. */
export const townSurplus = (settlement: SettlementRowView): ResourceAmountView[] =>
  settlement.supply.filter((s) => supplyHas(s) > s.uses).map((s) => ({ id: s.id, name: s.name, amount: supplyHas(s) - s.uses }));

/** A good a town has a surplus of or is short of, with the other towns it could trade it with; amounts are a day. */
export interface TradeGood extends ResourceAmountView {
  /** The nearest first; `daysAway` is null if no roads lead there. `foreignKingdom` names the kingdom holding the town if it isn't the home town's ("Unclaimed" for none); null if it is. */
  towns: { id: string; name: string; amount: number; daysAway: number | null; foreignKingdom: string | null }[];
  /** For a surplus: the nearest port to export it through, with how many days away it is (0 in the town itself) and the share of the price merchants pay there; null if there is none. */
  port: TradePort | null;
}

/** A port a town can export through. */
export interface TradePort {
  townId: string;
  townName: string;
  daysAway: number | null;
  buysAt: number;
}

/** The nearest port `home` can export through, itself first; null if no town has one. */
export const nearestPort = (home: SettlementRowView, settlements: SettlementRowView[]): TradePort | null => {
  const ports = settlements.flatMap((s) => s.buildings.flatMap((b) => (b.port ? [{ townId: s.id, townName: s.name, daysAway: s.id === home.id ? 0 : (home.daysTo[s.id] ?? null), buysAt: b.port.buysAt }] : [])));
  return ports.sort((x, y) => (x.daysAway ?? Infinity) - (y.daysAway ?? Infinity))[0] ?? null;
};

/** Each of `goods` with the towns other than `home` that `goodsOf` finds it in. */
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

/** A town's surplus, with the other towns short of each good. */
export const tradeSurplus = (home: SettlementRowView, settlements: SettlementRowView[]): TradeGood[] => {
  const port = nearestPort(home, settlements);
  return withTowns(townSurplus(home), home, settlements, townDemands).map((g) => ({ ...g, port }));
};

/** What a town is short of, with the other towns that have a surplus of each good. */
export const tradeDemand = (home: SettlementRowView, settlements: SettlementRowView[]): TradeGood[] => withTowns(townDemands(home), home, settlements, townSurplus);

/** How many times as fast as usual goods rot before it is worth a warning. */
const FAST_ROT = 1.5;
/** How much of what it can a market sold, from 0 to 1. */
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

  // The market: whether it has goods to sell, and enough workers to sell them.
  if (b.retails) {
    const bare = nearlyOut(settlement).map((g) => g.name.toLowerCase());
    if (bare.length > 0) return problem(`nearly out of ${bare.join(" and ")}`);
    if (shareUsed(stats) >= NEARLY_ALL) return problem("too few sellers");
    return fine(`well stocked · sellers ${percent(shareUsed(stats))} busy`);
  }

  // The carters' yard: whether it has carters for its wagons, and how many are on the road.
  if (b.wagons) {
    const { count, usable, out, filled } = b.wagons;
    if (usable < count) return problem(`carters for only ${formatNumber(usable)} of ${formatNumber(count)} wagons`);
    return fine(`${formatNumber(out)} of ${formatNumber(count)} wagons on the road${filled === null ? "" : ` · ${percent(filled)} full`}`);
  }

  // The port: whether its hold has room, and how busy its quays are.
  if (b.port) {
    const held = b.port.hold.reduce((n, g) => n + g.amount, 0);
    if (b.port.holdLimit > 0 && held >= b.port.holdLimit) return problem("hold full: exports wait");
    return fine(`quays ${percent(shareUsed(stats))} busy · ${formatNumber(held)} waiting to ship`);
  }

  // The trading hall: what the town is short of.
  if (b.trades) return fine(`short of ${townDemands(settlement).map((d) => d.name.toLowerCase()).join(" and ") || "nothing"}`);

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
  // Batches come in only now and then, so they show at their pace; a harvest as it comes in.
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

/** What is wrong in a town, most pressing first; empty if all is well. */
export const settlementWarnings = (settlement: SettlementRowView, stats: BuildingStatsView[] | null, agreements: AgreementView[] = []): string[] => {
  const { buildings, stockpile } = settlement;
  const warnings: string[] = [];

  // Goods that soon run out.
  for (const { name, daysLeft } of storeRows(settlement, stats)) {
    if (daysLeft === null || daysLeft >= FEW_DAYS) continue;
    warnings.push(`Low on ${name.toLowerCase()}: ${formatNumber(daysLeft)} day${daysLeft === 1 ? "" : "s"} left`);
  }

  // Goods its buildings make too little of.
  const statsOf = (b: BuildingView) => stats?.find((s) => s.kindId === b.kind.id) ?? null;
  const isAtLimit = (b: BuildingView) => b.retails && shareUsed(statsOf(b)) >= NEARLY_ALL;
  for (const s of settlement.supply.filter((s) => supplyVerdict(s) === "short")) {
    const trade = s.imports > 0 || s.exports > 0 ? " with its agreements" : "";
    warnings.push(`Short of ${s.name.toLowerCase()}: has only ${Math.floor((Math.max(0, supplyHas(s)) / s.uses) * 100)}% of what it uses${trade}`);
  }

  // Goods agreed to come in that don't.
  for (const a of agreements.filter((a) => a.to.id === settlement.id && !a.export && isBehind(a))) {
    warnings.push(`${a.resource.name} from ${a.from.name} behind: ${shortfallText(a)}`);
  }

  // Buildings held back by a lack of workers or supplies, but for those turned off.
  for (const b of buildings.filter((b) => b.enabled)) {
    const empty = b.staffNeeded - b.staffAssigned;
    if (empty > 0) warnings.push(`${b.kind.name}: ${formatNumber(empty)} job${empty === 1 ? "" : "s"} empty`);
    if (b.supplied !== null && b.supplied < 1) warnings.push(`${b.kind.name}: only ${Math.floor(b.supplied * 100)}% of its supplies`);
    if (b.rotSpeed !== null && b.rotSpeed >= FAST_ROT) warnings.push(`${b.kind.name}: goods rot ${b.rotSpeed.toFixed(1)} times as fast, for lack of work`);
    if (isAtLimit(b)) warnings.push(`${b.kind.name}: can't sell any more goods`);
  }

  // Storehouses with rooms kept for some goods can lose others long before they are full.
  const losses = buildings.map(overflowLosses).filter((l) => l !== "").join(", ");
  if (stockpile.capacity > 0 && (losses || stockpile.used >= stockpile.capacity * NEARLY_ALL)) {
    warnings.push(`Storehouses ${Math.floor((stockpile.used / stockpile.capacity) * 100)}% full${losses ? `: losing ${losses} a day` : ""}`);
  }
  return warnings;
};
