import type { BuildingStatsView, CoinsView, ProductionView, ResourceAmountView, ResourceRateView } from "@/types";

/** A whole number with thousands separators, e.g. `17,000`. */
export const formatNumber = (n: number): string => n.toLocaleString("en-US");

/** Coins as `4,500 gold, 12 silver`, or `nothing` without any. */
export const formatCoins = (coins: CoinsView[]): string =>
  coins.map((c) => `${formatNumber(c.amount)} ${c.name.toLowerCase()}`).join(", ") || "nothing";

/** Money in one coin, to two decimals at most, e.g. `12.5`. */
export const formatMoney = (n: number): string => n.toLocaleString("en-US", { maximumFractionDigits: 2 });

/** Money in one coin with its name, shortened when large, e.g. `4.5k gold` or `12.34 gold`. */
export const formatMoneyShort = (n: number, coin: string): string =>
  `${n >= 1000 ? formatShort(Math.floor(n)) : formatMoney(Math.floor(n * 100) / 100)} ${coin.toLowerCase()}`;

/** A whole number cut to about three digits, e.g. `1.23m`, `4.3k` or `422k`. Rounded down, so it never shows more than there is. */
export const formatShort = (n: number): string => {
  const [unit, suffix] = n >= 1e6 ? [1e6, "m"] : n >= 1e3 ? [1e3, "k"] : [1, ""];
  const digits = n >= unit * 100 ? 0 : n >= unit * 10 ? 1 : 2;
  const step = unit / 10 ** digits;
  return unit === 1 ? formatNumber(n) : `${formatNumber(Math.floor(n / step) / 10 ** digits)}${suffix}`;
};

/** A game date as `1 January 1100`. */
export const formatDate = (year: number, monthName: string, day: number): string => `${day} ${monthName} ${year}`;

/** Amounts as `1,200 Crop, 300 Wood`, or `nothing` without any. */
export const formatAmounts = (list: ResourceAmountView[]): string => list.map((a) => `${formatNumber(a.amount)} ${a.name}`).join(", ") || "nothing";

/** What a building makes over `days` at its `pace`, such as "1,400 wood". */
export const formatPace = (pace: ResourceRateView[], days: number): string =>
  formatAmounts(pace.map((g) => ({ ...g, amount: Math.round(g.amount * days) })));

/** A number of days, as `5 days`. */
export const formatDays = (days: number): string => `${formatNumber(days)} day${days === 1 ? "" : "s"}`;

/** A change with its sign, e.g. `+1,200` or `−300`. */
export const formatChange = (n: number): string => `${n > 0 ? "+" : n < 0 ? "−" : ""}${formatNumber(Math.abs(n))}`;

/** The days some stats cover, as `last 7 days`. */
export const formatPeriod = (stats: BuildingStatsView[] | null): string => {
  const days = stats?.[0]?.days ?? null;
  if (days === null) return "";
  return days === 0 ? "no days yet" : days === 1 ? "last day" : `last ${days} days`;
};

const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

/** When a building's next batch or harvest comes in. */
export const formatNextBatch = (p: ProductionView): string => {
  if (p.perDays !== null) return `Next: ${formatNumber(p.ready)} ready ${inDays(p.daysLeft)}, +${formatAmounts(p.expected)}`;
  if (p.ready === 0) return `Resting: sows ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`;
  if (p.harvestDaysLeft !== null) {
    return `Harvesting: +${formatAmounts(p.expected)} ${inDays(p.daysLeft)}, ${formatNumber(p.harvestDaysLeft)} day${p.harvestDaysLeft === 1 ? "" : "s"} left`;
  }
  return `Growing: +${formatAmounts(p.expected)} from ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`;
};
