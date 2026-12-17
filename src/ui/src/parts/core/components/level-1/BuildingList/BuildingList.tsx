import { Fragment } from "react";
import type { BuildingStatsView, BuildingView } from "@/types";
import { formatAmounts as amounts, formatChange, formatCoins, formatNextBatch, formatNumber, formatPace } from "@/utils/format";
import { efficiencyOf, staffOf, statsOf, subBuildingsOf } from "@/utils/settlement";
import CoinAmounts from "../CoinAmounts/CoinAmounts";
import StockpileCard from "../StockpileCard/StockpileCard";

interface BuildingListProps {
  buildings: BuildingView[];
  stats: BuildingStatsView[] | null;
}

const describeStats = (b: BuildingView, s: BuildingStatsView): string[] => {
  const lines: string[] = [];
  if (b.production) lines.push(`Made: ${amounts(s.produced)}`);
  if (b.production?.perDays && s.days > 0) lines.push(`Pace: ${formatPace(b.production.pace, s.days)}`);
  if (s.consumed.length > 0) lines.push(`Used: ${amounts(s.consumed)}`);
  if (b.retails) {
    const limit = s.moved ? `${formatNumber(s.moved.used)}/${formatNumber(s.moved.capacity)} goods` : amounts(s.sold);
    lines.push(`Sold: ${limit}${s.sold.length > 0 ? ` for ${formatCoins(s.earned)}` : ""}`);
    if (s.sold.length > 0) lines.push(`Goods: ${amounts(s.sold)}`);
  }
  if (s.rotted.length > 0) lines.push(`Lost: ${amounts(s.rotted)}`);
  if (s.stockChange) {
    lines.push(`Change: ${s.stockChange.map((c) => `${formatChange(c.change)} ${c.name}`).join(", ") || "none"}`);
  }
  return lines;
};

const BuildingList = ({ buildings, stats }: BuildingListProps) => {

  const parents = buildings.filter((b) => b.managedBy === null);
  if (parents.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-3">
      {parents.map((b) => {
        const subs = subBuildingsOf(b, buildings);
        const parts = [b, ...subs];
        const efficiency = efficiencyOf(b, buildings, stats);
        const staff = staffOf(b, buildings);
        const kinds = staff.workers.map((w) => `${w.name}${w.count === 1 ? "" : "s"}`).join(", ");
        const workers = staff.needed > 0 ? `${formatNumber(staff.assigned)}/${formatNumber(staff.needed)} ${kinds}` : "";
        const lines = parts.flatMap((part) => {
          const s = statsOf(part, stats);
          return s ? describeStats(part, s) : [];
        });
        return (
          <li key={b.kind.id}>
            <div className="flex items-baseline justify-between gap-2">
              <span className="font-semibold">
                {b.kind.name}
                {efficiency !== null && <span className="ml-1 font-normal tabular-nums">({Math.round(efficiency * 100)}%)</span>}
                {!b.enabled && <span className="ml-1 font-normal text-muted-foreground">(turned off)</span>}
                {subs.length === 0 && b.count > 1 && <span className="ml-1 font-normal text-muted-foreground tabular-nums">×{formatNumber(b.count)}</span>}
              </span>
              <span className={`text-right text-[10px] tabular-nums ${staff.assigned < staff.needed ? "text-foreground" : "text-muted-foreground"}`}>{workers}</span>
            </div>
            {subs.length > 0 && (
              <div className="text-muted-foreground tabular-nums">
                {subs.map((c) => [`${c.kind.name} ×${formatNumber(c.count)}`, c.acres !== null ? `${formatNumber(c.acres)} acres` : null, c.enabled ? null : "turned off"].filter(Boolean).join(" · ")).join(", ")}
              </div>
            )}
            {lines.map((line) => (
              <div key={line} className="tabular-nums">{line}</div>
            ))}
            {parts.map((part) => part.production && <div key={part.kind.id} className="text-muted-foreground tabular-nums">{formatNextBatch(part.production)}</div>)}
            {b.treasury !== null && <div className="text-muted-foreground">Treasury: <CoinAmounts coins={b.treasury} /></div>}
            {parts.map((part) => (
              <Fragment key={part.kind.id}>
                {part.demands.length > 0 && <div className="text-[10px] text-muted-foreground tabular-nums">Wants: {amounts(part.demands)}</div>}
                {part.overflowLosses.length > 0 && <div className="font-semibold tabular-nums">Too full: loses {amounts(part.overflowLosses)} a day</div>}
                {part.stockpile && (
                  <div className="mt-1">
                    <StockpileCard stockpile={part.stockpile} />
                  </div>
                )}
              </Fragment>
            ))}
          </li>
        );
      })}
    </ul>
  );
};

export default BuildingList;
