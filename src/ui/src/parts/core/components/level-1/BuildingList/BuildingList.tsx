import type { BuildingStatsView, BuildingView, ProductionView } from "@/types";
import { formatAmounts as amounts, formatChange, formatCoins, formatNumber } from "@/utils/format";
import CoinAmounts from "../CoinAmounts/CoinAmounts";
import StockpileCard from "../StockpileCard/StockpileCard";

interface BuildingListProps {
  buildings: BuildingView[];
  /** What each did over the chosen time range; null while loading. */
  stats: BuildingStatsView[] | null;
}

const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

/** When a building's next batch or harvest comes in. */
const describeNext = (p: ProductionView): string => {
  if (p.perDays !== null) return `Next: ${formatNumber(p.ready)} ready ${inDays(p.daysLeft)}, +${amounts(p.expected)}`;
  if (p.ready === 0) return `Resting: sows ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`;
  if (p.harvestDaysLeft !== null) {
    return `Harvesting: +${amounts(p.expected)} ${inDays(p.daysLeft)}, ${formatNumber(p.harvestDaysLeft)} day${p.harvestDaysLeft === 1 ? "" : "s"} left`;
  }
  return `Growing: +${amounts(p.expected)} from ${p.day} ${p.monthName}, ${inDays(p.daysLeft)}`;
};

/** What a building did over the time range, one line for each thing its kind does. */
const describeStats = (b: BuildingView, s: BuildingStatsView): string[] => {
  const lines: string[] = [];
  if (b.production) lines.push(`Made: ${amounts(s.produced)}`);
  if (s.consumed.length > 0) lines.push(`Used: ${amounts(s.consumed)}`);
  if (b.retails) {
    const limit = s.moved ? `${formatNumber(s.moved.used)}/${formatNumber(s.moved.capacity)} goods` : amounts(s.sold);
    lines.push(`Sold: ${limit}${s.sold.length > 0 ? ` for ${formatCoins(s.earned)}` : ""}`);
    if (s.sold.length > 0) lines.push(`Goods: ${amounts(s.sold)}`);
  } else if (s.moved && b.market && !b.stewards) lines.push(`Moved: ${formatNumber(s.moved.used)}/${formatNumber(s.moved.capacity)} goods`);
  if (b.market) lines.push(`Sold: ${amounts(s.sold)}${s.sold.length > 0 ? ` for ${formatCoins(s.earned)}` : ""}`);
  if (b.market) lines.push(`Bought: ${amounts(s.bought)}${s.bought.length > 0 ? ` for ${formatCoins(s.spent)}` : ""}`);
  if (s.rotted.length > 0) lines.push(`Lost: ${amounts(s.rotted)}`);
  if (s.stockChange) {
    lines.push(`Change: ${s.stockChange.map((c) => `${formatChange(c.change)} ${c.name}`).join(", ") || "none"}`);
  }
  return lines;
};

const BuildingList = ({ buildings, stats }: BuildingListProps) => {

  if (buildings.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-3">
      {buildings.map((b) => {
        const s = stats?.find((s) => s.kindId === b.kind.id) ?? null;
        const efficiency = b.enabled ? (s?.efficiency ?? null) : null;
        const kinds = b.workers.map((w) => `${w.name}${w.count === 1 ? "" : "s"}`).join(", ");
        const workers = b.staffNeeded > 0 ? `${formatNumber(b.staffAssigned)}/${formatNumber(b.staffNeeded)} ${kinds}` : "";
        return (
          <li key={b.kind.id}>
            <div className="flex items-baseline justify-between gap-2">
              <span className="font-semibold">
                {b.kind.name}
                {efficiency !== null && <span className="ml-1 font-normal tabular-nums">({Math.round(efficiency * 100)}%)</span>}
                {!b.enabled && <span className="ml-1 font-normal text-muted-foreground">(turned off)</span>}
                {b.count > 1 && <span className="ml-1 font-normal text-muted-foreground tabular-nums">×{formatNumber(b.count)}</span>}
              </span>
              <span className={`text-right text-[10px] tabular-nums ${b.staffAssigned < b.staffNeeded ? "text-foreground" : "text-muted-foreground"}`}>{workers}</span>
            </div>
            {s && describeStats(b, s).map((line) => (
              <div key={line} className="tabular-nums">{line}</div>
            ))}
            {b.production && <div className="text-muted-foreground tabular-nums">{describeNext(b.production)}</div>}
            {b.carts && <div className="tabular-nums">Carts: {formatNumber(b.carts.away)}/{formatNumber(b.carts.count)} on the road</div>}
            {b.directs && b.enabled && <div className="tabular-nums">Directs: {formatNumber(b.directs.used)}/{formatNumber(b.directs.capacity)} carts on the road</div>}
            {b.treasury !== null && <div className="text-muted-foreground">Treasury: <CoinAmounts coins={b.treasury} /></div>}
            {b.market && b.enabled && (
              <div className="text-[10px] text-muted-foreground tabular-nums">
                <div>Supply: {amounts(b.market.supply)}</div>
                <div>Demand: {amounts(b.market.demand)}</div>
                {b.market.resale > 0 && <div>Resells up to {formatNumber(b.market.resale)} goods for other kingdoms</div>}
              </div>
            )}
            {b.demands.length > 0 && <div className="text-[10px] text-muted-foreground tabular-nums">Wants: {amounts(b.demands)}</div>}
            {b.overflowLosses.length > 0 && <div className="font-semibold tabular-nums">Too full: loses {amounts(b.overflowLosses)} a day</div>}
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
