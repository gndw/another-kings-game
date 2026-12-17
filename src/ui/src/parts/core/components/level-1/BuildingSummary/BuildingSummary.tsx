import type { BuildingStatsView, BuildingView, SettlementRowView } from "@/types";
import { formatNumber } from "@/utils/format";
import { buildingStatus, efficiencyOf, subBuildingsOf } from "@/utils/settlement";

interface BuildingSummaryProps {
  settlement: SettlementRowView;
  stats: BuildingStatsView[] | null;
  openBuildingId: string | null;
  onEnterBuilding: (kindId: string, top: number) => void;
  onLeaveBuilding: () => void;
}

const BuildingSummary = ({ settlement, stats, openBuildingId, onEnterBuilding, onLeaveBuilding }: BuildingSummaryProps) => {

  const { buildings } = settlement;
  const isShown = (b: BuildingView): boolean =>
    Boolean(b.stockpile || b.production || b.retails || b.trades || b.wagons || b.port) || subBuildingsOf(b, buildings).some(isShown);
  const shown = buildings.filter((b) => b.managedBy === null && isShown(b));
  if (shown.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {shown.map((b) => {
        const efficiency = efficiencyOf(b, buildings, stats);
        const status = buildingStatus(b, settlement, stats);
        const hasSubs = subBuildingsOf(b, buildings).length > 0;
        return (
          <li
            key={b.kind.id}
            className={`-mx-1 flex items-baseline justify-between gap-3 rounded-sm px-1 hover:bg-muted ${openBuildingId === b.kind.id ? "bg-muted" : ""}`}
            onMouseEnter={(e) => onEnterBuilding(b.kind.id, e.currentTarget.getBoundingClientRect().top)}
            onMouseLeave={onLeaveBuilding}
          >
            <span className="shrink-0">
              <span className="font-semibold">{b.kind.name}</span>
              {efficiency !== null && ` (${Math.round(efficiency * 100)}%)`}
              {!hasSubs && b.count > 1 && <span className="text-muted-foreground"> ×{formatNumber(b.count)}</span>}
            </span>
            <span className={`text-right ${status.isProblem ? "font-semibold" : "text-muted-foreground"}`}>{status.text}</span>
          </li>
        );
      })}
    </ul>
  );
};

export default BuildingSummary;
