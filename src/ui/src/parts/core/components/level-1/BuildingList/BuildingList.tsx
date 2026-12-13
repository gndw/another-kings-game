import type { BuildingView, ProductionView, ResourceAmountView } from "@/types";
import { formatCoins, formatNumber } from "@/utils/format";
import StockpileCard from "../StockpileCard/StockpileCard";

interface BuildingListProps {
  buildings: BuildingView[];
}

const amounts = (list: ResourceAmountView[]) => list.map((a) => `${formatNumber(a.amount)} ${a.name}`).join(", ");

const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

/** What a building makes, and when its next batch or harvest comes in. */
const describeProduction = (p: ProductionView): string[] => {
  if (p.perDays !== null) {
    return [`+${amounts(p.full)} every ${p.perDays} days`, `Next: ${formatNumber(p.ready)} ready ${inDays(p.daysLeft)}, +${amounts(p.expected)}`];
  }
  if (p.ready === 0) return [`Resting: sows ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`];
  if (p.harvestDaysLeft !== null) {
    return [`Harvesting: +${amounts(p.expected)} ${inDays(p.daysLeft)}`, `${formatNumber(p.harvestDaysLeft)} day${p.harvestDaysLeft === 1 ? "" : "s"} of harvest left`];
  }
  return [`Growing: +${amounts(p.expected)}`, `Harvest from ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`];
};

const BuildingList = ({ buildings }: BuildingListProps) => {

  if (buildings.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-2">
      {buildings.map((b) => {
        const holds = b.internalStorage.filter((h) => h.amount > 0).map((h) => `${formatNumber(h.amount)}/${formatNumber(h.capacity)} ${h.name}`).join(", ");
        const kinds = b.workers.map((w) => `${w.name}${w.count === 1 ? "" : "s"}`).join(", ");
        const workers = b.staffNeeded > 0 ? `${formatNumber(b.staffAssigned)}/${formatNumber(b.staffNeeded)} ${kinds}` : "";
        return (
          <li key={b.kind.id}>
            <div className="flex items-baseline justify-between gap-2">
              <span className="font-semibold">
                {b.kind.name}
                {b.count > 1 && <span className="ml-1 font-normal text-muted-foreground tabular-nums">×{formatNumber(b.count)}</span>}
              </span>
              <span className="text-right text-[10px] tabular-nums">
                <span className={b.staffAssigned < b.staffNeeded ? "text-foreground" : "text-muted-foreground"}>{workers}</span>
              </span>
            </div>
            {b.administers && <div className="text-muted-foreground">Runs the town's logistics</div>}
            {b.stewards && <div className="text-muted-foreground">Runs the kingdom's trade</div>}
            {b.retails && <div className="text-muted-foreground">Sells food and fuel to households</div>}
            {b.treasury !== null && <div className="tabular-nums">Treasury: {formatCoins(b.treasury)}</div>}
            {b.cargoPerDay !== null && <div className="text-muted-foreground tabular-nums">Ships up to {formatNumber(b.cargoPerDay)} goods overseas / day</div>}
            {b.market && (
              <div className="text-[10px] text-muted-foreground tabular-nums">
                <div>Supply: {amounts(b.market.supply) || "nothing"}</div>
                <div>Demand: {amounts(b.market.demand) || "nothing"}</div>
                {b.market.resale > 0 && <div>Resells up to {formatNumber(b.market.resale)} goods for other kingdoms</div>}
              </div>
            )}
            {b.logistics !== null && (
              <div className="text-muted-foreground tabular-nums">Logistics: {formatNumber(b.logistics.used)}/{formatNumber(b.logistics.capacity)} goods moved today</div>
            )}
            {b.demands.length > 0 && <div className="text-[10px] tabular-nums">Wants: {amounts(b.demands)}</div>}
            {b.efficiency !== null && (
              <div className={`tabular-nums ${b.efficiency < 1 ? "text-foreground" : "text-muted-foreground"}`}>Efficiency {Math.round(b.efficiency * 100)}%</div>
            )}
            {b.production && describeProduction(b.production).map((line) => (
              <div key={line} className="text-muted-foreground tabular-nums">{line}</div>
            ))}
            {b.workers.length > 0 && <div className="text-muted-foreground tabular-nums">Wage: {b.workers.map((w) => formatCoins(w.wage)).join(" / ")} a day</div>}
            {b.consumes.length > 0 && <div className="text-muted-foreground tabular-nums">−{amounts(b.consumes)} / day</div>}
            {holds && <div className="text-[10px] text-muted-foreground tabular-nums">Holds: {holds}</div>}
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
