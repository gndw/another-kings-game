import { formatChange, formatNumber } from "@/utils/format";
import type { StoreRow } from "@/utils/settlement";

interface StoreListProps {
  rows: StoreRow[];
}

/** What a town holds: how much, how that changed, and how long it lasts. */
const StoreList = ({ rows }: StoreListProps) => {

  if (rows.length === 0) {
    return <div className="text-muted-foreground">Empty</div>;
  }

  return (
    <ul className="grid grid-cols-[1fr_auto_auto_auto] gap-x-4 gap-y-0.5 text-right tabular-nums">
      {rows.map((r) => (
        <li key={r.id} className="col-span-4 grid grid-cols-subgrid">
          <span className="text-left font-semibold">{r.name}</span>
          <span>{formatNumber(r.amount)}</span>
          <span className="text-muted-foreground">{formatChange(r.change)}</span>
          <span className={r.daysLeft === null ? "text-muted-foreground" : ""}>{r.daysLeft === null ? "not used" : `${formatNumber(r.daysLeft)} days left`}</span>
        </li>
      ))}
    </ul>
  );
};

export default StoreList;
