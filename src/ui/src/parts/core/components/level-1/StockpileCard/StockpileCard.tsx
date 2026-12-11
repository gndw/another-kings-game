import type { StockpileView } from "@/types";
import { formatNumber } from "@/utils/format";

interface StockpileCardProps {
  stockpile: StockpileView;
}

const StockpileCard = ({ stockpile }: StockpileCardProps) => {

  const fill = stockpile.capacity > 0 ? Math.min(1, stockpile.used / stockpile.capacity) : 0;

  return (
    <div className="flex flex-col gap-2">
      <div className="flex items-baseline justify-between gap-3 text-xs tabular-nums">
        <span className="text-muted-foreground">{stockpile.capacity > 0 ? "Stored" : "No storage"}</span>
        <span>{formatNumber(stockpile.used)} / {formatNumber(stockpile.capacity)}</span>
      </div>
      <div className="h-1.5 overflow-hidden rounded-full bg-muted">
        <div className="h-full bg-foreground/60" style={{ width: `${fill * 100}%` }} />
      </div>
      {stockpile.goods.length > 0 ? (
        <ul className="flex flex-col gap-0.5 text-xs">
          {stockpile.goods.map((g) => (
            <li key={g.id} className="flex justify-between gap-3 tabular-nums">
              <span>{g.name}</span>
              <span>{formatNumber(g.amount)}</span>
            </li>
          ))}
        </ul>
      ) : (
        <div className="text-xs text-muted-foreground">Empty</div>
      )}
    </div>
  );
};

export default StockpileCard;
