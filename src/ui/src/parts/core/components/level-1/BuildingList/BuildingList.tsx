import type { BuildingView, ResourceAmountView } from "@/types";
import { formatNumber } from "@/utils/format";
import StockpileCard from "../StockpileCard/StockpileCard";

interface BuildingListProps {
  buildings: BuildingView[];
}

const amounts = (list: ResourceAmountView[]) => list.map((a) => `${formatNumber(a.amount)} ${a.name}`).join(", ");

const BuildingList = ({ buildings }: BuildingListProps) => {

  if (buildings.length === 0) {
    return <div className="text-sm text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-2.5">
      {buildings.map((b) => (
        <li key={b.kind.id} className={b.status === "inactive" ? "text-muted-foreground" : ""}>
          <div className="flex items-baseline justify-between gap-3">
            <span className="font-semibold">{b.kind.name}</span>
            <span className="text-xs text-muted-foreground">{b.levelName} / {b.kind.maxLevel}</span>
          </div>
          <div className="text-[11px] tracking-[0.15em] uppercase">
            {b.status === "active" ? "Active" : "Inactive: not enough to consume"}
          </div>
          <div className="text-xs text-muted-foreground tabular-nums">
            {b.produces.length > 0 && <div>Makes {amounts(b.produces)} a month</div>}
            {b.consumes.length > 0 && <div>Uses {amounts(b.consumes)} a month</div>}
            {b.acres !== null && <div>{formatNumber(b.acres)} acres</div>}
            {b.nextUpgrade && <div>Next: {b.nextUpgrade.name}, {amounts(b.nextUpgrade.cost)}</div>}
          </div>
          {b.stockpile && (
            <div className="mt-1.5">
              <StockpileCard stockpile={b.stockpile} />
            </div>
          )}
        </li>
      ))}
    </ul>
  );
};

export default BuildingList;
