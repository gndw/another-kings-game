import type { CoinsView } from "@/types";

/** A whole number with thousands separators, e.g. `17,000`. */
export const formatNumber = (n: number): string => n.toLocaleString("en-US");

/** Coins as `4,500 gold, 12 silver`, or `nothing` without any. */
export const formatCoins = (coins: CoinsView[]): string =>
  coins.map((c) => `${formatNumber(c.amount)} ${c.name.toLowerCase()}`).join(", ") || "nothing";

/** A game date as `1 January 1100`. */
export const formatDate = (year: number, monthName: string, day: number): string => `${day} ${monthName} ${year}`;
