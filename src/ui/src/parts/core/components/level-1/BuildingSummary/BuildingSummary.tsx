import type { BuildingStatsView, SettlementRowView } from "@/types";
import { formatNumber } from "@/utils/format";
import { buildingStatus } from "@/utils/settlement";

interface BuildingSummaryProps {
  settlement: SettlementRowView;
  /** What each building did over the last week; null while loading. */
  stats: BuildingStatsView[] | null;
  /** The id of the kind whose panel is open; null if none is. */
  openBuildingId: string | null;
  /** The mouse came onto a building, which opens its panel level with its line (`top`, in pixels from the top of the window), or left it. */
  onEnterBuilding: (kindId: string, top: number) => void;
  onLeaveBuilding: () => void;
}

/** The buildings that store, make, sell, trade or carry something, one line each with what to notice about it; problems stand out. */
const BuildingSummary = ({ settlement, stats, openBuildingId, onEnterBuilding, onLeaveBuilding }: BuildingSummaryProps) => {

  const shown = settlement.buildings.filter((b) => b.stockpile || b.production || b.retails || b.trades || b.wagons || b.port);
  if (shown.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {shown.map((b) => {
        const s = stats?.find((s) => s.kindId === b.kind.id) ?? null;
        const status = buildingStatus(b, settlement, s);
        return (
          <li
            key={b.kind.id}
            className={`-mx-1 flex items-baseline justify-between gap-3 rounded-sm px-1 hover:bg-muted ${openBuildingId === b.kind.id ? "bg-muted" : ""}`}
            onMouseEnter={(e) => onEnterBuilding(b.kind.id, e.currentTarget.getBoundingClientRect().top)}
            onMouseLeave={onLeaveBuilding}
          >
            <span className="shrink-0">
              <span className="font-semibold">{b.kind.name}</span>
              {b.enabled && s?.efficiency != null && ` (${Math.round(s.efficiency * 100)}%)`}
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
