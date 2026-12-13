/** The time ranges a settlement's page can show its buildings' stats over, shortest first. The sim keeps a year of days. */
export interface TimeRange {
  /** Shown on its button. */
  id: "d" | "w" | "m" | "3m" | "y";
  /** Spelled out, for its tooltip. */
  label: string;
  days: number;
}

export const TIME_RANGES: TimeRange[] = [
  { id: "d", label: "Day", days: 1 },
  { id: "w", label: "Week", days: 7 },
  { id: "m", label: "Month", days: 30 },
  { id: "3m", label: "3 months", days: 90 },
  { id: "y", label: "Year", days: 365 },
];

export const DEFAULT_TIME_RANGE: TimeRange = TIME_RANGES[1];
