import type { BuildingStatsView, SettlementRowView } from "@/types";
import { formatNumber } from "@/utils/format";
import { buildingStatus } from "@/utils/settlement";

interface BuildingSummaryProps {
  settlement: SettlementRowView;
  /** What each building did over the last week; null while loading. */
  stats: BuildingStatsView[] | null;
}

/** The buildings that store, make, move or trade something, one line each with what to notice about it; problems stand out. */
const BuildingSummary = ({ settlement, stats }: BuildingSummaryProps) => {

  const shown = settlement.buildings.filter((b) => b.stockpile || b.production || b.market || b.retails || b.carts);
  if (shown.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {shown.map((b) => {
        const s = stats?.find((s) => s.kindId === b.kind.id) ?? null;
        const status = buildingStatus(b, settlement, s);
        return (
          <li key={b.kind.id} className="flex items-baseline justify-between gap-3">
            <span className="shrink-0">
              <span className="font-semibold">{b.kind.name}</span>
              {s?.efficiency != null && ` (${Math.round(s.efficiency * 100)}%)`}
              {b.count > 1 && <span className="text-muted-foreground"> ×{formatNumber(b.count)}</span>}
            </span>
            <span className={`text-right ${status.isProblem ? "font-semibold" : "text-muted-foreground"}`}>{status.text}</span>
          </li>
        );
      })}
    </ul>
  );
};

export default BuildingSummary;
