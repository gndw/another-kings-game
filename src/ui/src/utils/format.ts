/** A whole number with thousands separators, e.g. `17,000`. */
export const formatNumber = (n: number): string => n.toLocaleString("en-US");

/** A game date as `1 January 1100`. */
export const formatDate = (year: number, monthName: string, day: number): string => `${day} ${monthName} ${year}`;
