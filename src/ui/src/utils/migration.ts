import type { MigrationSummaryView, MoveReason } from "@/types";
import { formatNumber } from "@/utils/format";

export const reasonText = (reason: MoveReason): string => (reason === "work" ? "for work" : "unhappy");

export const householdsText = (households: number, people: number, kind?: string): string =>
  `${formatNumber(households)} ${kind ? `${kind.toLowerCase()} ` : ""}household${households === 1 ? "" : "s"} (${formatNumber(people)} ${people === 1 ? "person" : "people"})`;

export const migrationNet = (m: MigrationSummaryView): number => m.arrived - m.left;

export const losingText = (m: MigrationSummaryView): string | null => {
  if (m.left <= m.arrived) return null;
  const why = [m.leftForWork > 0 && `${formatNumber(m.leftForWork)} for work`, m.leftUnhappy > 0 && `${formatNumber(m.leftUnhappy)} unhappy`].filter(Boolean).join(", ");
  return `Losing people: ${formatNumber(m.left - m.arrived)} more left than came in ${formatNumber(m.days)} days (${why})`;
};
