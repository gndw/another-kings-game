import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";
import type { StockpileView } from "@/types";
import { formatNumber } from "@/utils/format";

interface StockpileCardProps {
  stockpile: StockpileView;
}

const describeReserve = (stockpile: StockpileView) => {
  const filled = stockpile.reserveRoom - stockpile.reserved;
  const lines = [`Kept for reserves: ${formatNumber(filled)} / ${formatNumber(stockpile.reserveRoom)}`];
  if (stockpile.reserved > 0) {
    lines.push("Still missing:", ...stockpile.reservedGoods.map((g) => `${g.name}: ${formatNumber(g.amount)}`));
  }
  lines.push("Other goods can't fill it.");
  return lines.join("\n");
};

const StockpileCard = ({ stockpile }: StockpileCardProps) => {

  // The bar from the left: the reserve room (green when full; else yellow as far as it is filled, then white),
  // then the other goods held, in gray, then what is free.
  const share = (n: number) => (stockpile.capacity > 0 ? Math.max(0, n / stockpile.capacity) : 0);
  const room = Math.min(1, share(stockpile.reserveRoom));
  const filled = Math.min(room, share(stockpile.reserveRoom - stockpile.reserved));
  const full = stockpile.reserveRoom > 0 && stockpile.reserved === 0;
  const others = Math.min(1 - room, share(stockpile.used - (stockpile.reserveRoom - stockpile.reserved)));

  return (
    <div className="flex flex-col gap-1">
      <div className="flex items-center gap-2 tabular-nums">
        <HoverInfo text={stockpile.reserveRoom > 0 ? describeReserve(stockpile) : null}>
          <div className="flex h-1.5 flex-1 overflow-hidden rounded-full bg-muted">
            {full ? (
              <div className="h-full bg-gain" style={{ width: `${room * 100}%` }} />
            ) : (
              <>
                <div className="h-full bg-warning" style={{ width: `${filled * 100}%` }} />
                <div className="h-full bg-card" style={{ width: `${(room - filled) * 100}%` }} />
              </>
            )}
            <div className="h-full bg-foreground/60" style={{ width: `${others * 100}%` }} />
          </div>
        </HoverInfo>
        <span className="text-[10px] text-muted-foreground">
          {formatNumber(stockpile.used)} / {formatNumber(stockpile.capacity)}
        </span>
      </div>
      {stockpile.goods.length > 0 ? (
        <ul className="flex flex-col tabular-nums">
          {stockpile.goods.map((g) => (
            <li key={g.id} className="flex justify-between gap-2">
              <span>{g.name}</span>
              <span>{formatNumber(g.amount)}</span>
            </li>
          ))}
        </ul>
      ) : (
        <div className="text-muted-foreground">Empty</div>
      )}
    </div>
  );
};

export default StockpileCard;
