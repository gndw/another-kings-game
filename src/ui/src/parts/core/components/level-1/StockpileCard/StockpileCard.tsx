import type { StockpileView } from "@/types";
import { formatNumber } from "@/utils/format";

interface StockpileCardProps {
  stockpile: StockpileView;
}

const StockpileCard = ({ stockpile }: StockpileCardProps) => {

  const fill = stockpile.capacity > 0 ? Math.min(1, stockpile.used / stockpile.capacity) : 0;

  return (
    <div className="flex flex-col gap-1">
      <div className="flex items-center gap-2 tabular-nums">
        <div className="h-1 flex-1 overflow-hidden rounded-full bg-muted">
          <div className="h-full bg-foreground/60" style={{ width: `${fill * 100}%` }} />
        </div>
        <span className="text-[10px] text-muted-foreground">
          {formatNumber(stockpile.used)} / {formatNumber(stockpile.capacity)}
        </span>
      </div>
      {stockpile.goods.length > 0 ? (
        <ul className="grid grid-cols-2 gap-x-4 tabular-nums">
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
