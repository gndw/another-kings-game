/** A whole number with thousands separators, e.g. `17,000`. */
export const formatNumber = (n: number): string => n.toLocaleString("en-US");

/** An amount of gold, with one decimal when it is small, e.g. `5,000 gold` or `3.6 gold`. */
export const formatGold = (n: number): string => `${n.toLocaleString("en-US", { maximumFractionDigits: n < 100 ? 1 : 0 })} gold`;

/** A game date as `1 January 1100`. */
export const formatDate = (year: number, monthName: string, day: number): string => `${day} ${monthName} ${year}`;
