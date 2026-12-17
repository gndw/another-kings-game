import type { BuildingStatsView, CoinsView, ProductionView, ResourceAmountView, ResourceRateView } from "@/types";

export const formatNumber = (n: number): string => n.toLocaleString("en-US");

export const formatCoins = (coins: CoinsView[]): string =>
  coins.map((c) => `${formatNumber(c.amount)} ${c.name.toLowerCase()}`).join(", ") || "nothing";

export const balanceColor = (n: number): string => (n > 0 ? "text-gain" : n < 0 ? "text-loss" : "text-muted-foreground");

export const formatShort = (n: number): string => {
  const [unit, suffix] = n >= 1e6 ? [1e6, "m"] : n >= 1e3 ? [1e3, "k"] : [1, ""];
  const digits = n >= unit * 100 ? 0 : n >= unit * 10 ? 1 : 2;
  const step = unit / 10 ** digits;
  return unit === 1 ? formatNumber(n) : `${formatNumber(Math.floor(n / step) / 10 ** digits)}${suffix}`;
};

export const formatDate = (year: number, monthName: string, day: number): string => `${day} ${monthName} ${year}`;

export const formatAmounts = (list: ResourceAmountView[]): string => list.map((a) => `${formatNumber(a.amount)} ${a.name}`).join(", ") || "nothing";

export const formatPace = (pace: ResourceRateView[], days: number): string =>
  formatAmounts(pace.map((g) => ({ ...g, amount: Math.round(g.amount * days) })));

export const formatDays = (days: number): string => `${formatNumber(days)} day${days === 1 ? "" : "s"}`;

export const formatChange = (n: number): string => `${n > 0 ? "+" : n < 0 ? "−" : ""}${formatNumber(Math.abs(n))}`;

export const formatPeriod = (stats: BuildingStatsView[] | null): string => {
  const days = stats?.[0]?.days ?? null;
  if (days === null) return "";
  return days === 0 ? "no days yet" : days === 1 ? "last day" : `last ${days} days`;
};

const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

export const formatNextBatch = (p: ProductionView): string => {
  if (p.perDays !== null) return `Next: ${formatNumber(p.ready)} ready ${inDays(p.daysLeft)}, +${formatAmounts(p.expected)}`;
  if (p.ready === 0) return `Resting: sows ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`;
  if (p.harvestDaysLeft !== null) {
    return `Harvesting: +${formatAmounts(p.expected)} ${inDays(p.daysLeft)}, ${formatNumber(p.harvestDaysLeft)} day${p.harvestDaysLeft === 1 ? "" : "s"} left`;
  }
  return `Growing: +${formatAmounts(p.expected)} from ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`;
};
