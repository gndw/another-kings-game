import type { BuildingView, ResourceAmountView } from "@/types";
import { formatNumber } from "@/utils/format";
import StockpileCard from "../StockpileCard/StockpileCard";

interface BuildingListProps {
  buildings: BuildingView[];
}

const amounts = (list: ResourceAmountView[]) => list.map((a) => `${formatNumber(a.amount)} ${a.name}`).join(", ");

const BuildingList = ({ buildings }: BuildingListProps) => {

  if (buildings.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-2">
      {buildings.map((b) => {
        const inactive = b.status === "inactive";
        // One line of what it does each day and how big it is.
        const facts = [
          b.produces.length > 0 && `+${amounts(b.produces)}`,
          b.consumes.length > 0 && `−${amounts(b.consumes)}`,
          b.acres !== null && `${formatNumber(b.acres)} ac`,
        ].filter(Boolean);
        const holds = b.internalStorage.map((h) => `${formatNumber(h.amount)}/${formatNumber(h.capacity)} ${h.name}`).join(", ");
        const workers = b.workers.map((w) => `${formatNumber(w.count)} ${w.name}${w.count === 1 ? "" : "s"}`).join(", ");
        return (
          <li key={b.kind.id} className={inactive ? "text-muted-foreground" : ""}>
            <div className="flex items-baseline justify-between gap-2">
              <span className="font-semibold">{b.kind.name}</span>
              <span className="text-[10px] tracking-wider text-muted-foreground uppercase tabular-nums">
                {inactive && <span className="mr-1.5 text-foreground">Inactive</span>}
                Lv {b.level}/{b.kind.maxLevel}
              </span>
            </div>
            {b.administers && <div className="text-muted-foreground">Runs the town's logistics</div>}
            {b.stewards && <div className="text-muted-foreground">Runs the kingdom's trade</div>}
            {b.demands.length > 0 && <div className="text-[10px] tabular-nums">Wants: {amounts(b.demands)}</div>}
            {facts.length > 0 && <div className="text-muted-foreground tabular-nums">{facts.join(" · ")} / day</div>}
            {holds && <div className="text-[10px] text-muted-foreground tabular-nums">Holds: {holds}</div>}
            {workers && <div className="text-[10px] text-muted-foreground tabular-nums">Workers: {workers}</div>}
            {b.nextUpgrade && (
              <div className="text-[10px] text-muted-foreground tabular-nums">
                Next {b.nextUpgrade.name}: {amounts(b.nextUpgrade.cost)}
              </div>
            )}
            {b.stockpile && (
              <div className="mt-1">
                <StockpileCard stockpile={b.stockpile} />
              </div>
            )}
          </li>
        );
      })}
    </ul>
  );
};

export default BuildingList;
