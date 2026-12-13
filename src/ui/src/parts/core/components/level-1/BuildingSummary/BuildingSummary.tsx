import type { BuildingStatsView, BuildingView, CoinsView } from "@/types";
import { formatCoins, formatNumber } from "@/utils/format";

interface BuildingSummaryProps {
  buildings: BuildingView[];
  /** What each did over the chosen time range; null while loading. */
  stats: BuildingStatsView[] | null;
}

const inDays = (n: number) => (n === 1 ? "tomorrow" : `in ${formatNumber(n)} days`);

/** A sum to the nearest of its most valuable coin, which is enough at a glance. */
const roughly = (coins: CoinsView[]) => formatCoins(coins.slice(0, 1));

/** The one thing that matters most about a building: how full it is, its crop, its output or its money. */
const describe = (b: BuildingView, s: BuildingStatsView | null): string => {
  if (b.stockpile) return `${formatNumber(b.stockpile.used)} / ${formatNumber(b.stockpile.capacity)} stored`;
  if (b.production && b.production.perDays === null) {
    if (b.production.ready === 0) return `sows ${inDays(b.production.daysLeft)}`;
    if (b.production.harvestDaysLeft === null) return `harvest ${inDays(b.production.daysLeft)}`;
  }
  if (!s) return "";
  if (b.carts && s.moved) return `${formatNumber(s.moved.used)} goods moved`;
  if (b.production) return s.produced.map((g) => `+${formatNumber(g.amount)} ${g.name.toLowerCase()}`).join(", ") || "nothing made";
  const money = [s.earned.length > 0 && `+${roughly(s.earned)}`, s.spent.length > 0 && `−${roughly(s.spent)}`].filter(Boolean);
  return money.join(" · ") || "no trade";
};

/** The buildings that store, make, move or trade something, one line each. */
const BuildingSummary = ({ buildings, stats }: BuildingSummaryProps) => {

  const shown = buildings.filter((b) => b.stockpile || b.production || b.market || b.retails || b.carts);
  if (shown.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {shown.map((b) => {
        const s = stats?.find((s) => s.kindId === b.kind.id) ?? null;
        return (
          <li key={b.kind.id} className="flex items-baseline justify-between gap-3">
            <span>
              <span className="font-semibold">{b.kind.name}</span>
              {s?.efficiency != null && ` (${Math.round(s.efficiency * 100)}%)`}
              {b.count > 1 && <span className="text-muted-foreground"> ×{formatNumber(b.count)}</span>}
            </span>
            <span className="text-right text-muted-foreground">{describe(b, s)}</span>
          </li>
        );
      })}
    </ul>
  );
};

export default BuildingSummary;
