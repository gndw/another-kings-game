import type { SupplyView } from "@/types";
import { balanceColor, formatChange, formatNumber } from "@/utils/format";
import { supplyHas } from "@/utils/settlement";

interface SupplyListProps {
  supply: SupplyView[];
}

const HEAD = "text-[10px] text-muted-foreground";

/** What came in and went out of a good of late, against what was agreed, such as "In: 85 a day of 120 agreed". */
const describeTrade = (s: SupplyView): string =>
  [
    s.imports > 0 && `In: ${formatNumber(Math.round(s.imported))} a day of ${formatNumber(s.imports)} agreed`,
    s.exports > 0 && `Out: ${formatNumber(Math.round(s.exported))} a day of ${formatNumber(s.exports)} agreed`,
  ]
    .filter(Boolean)
    .join("\n");

/**
 * Each good a town uses: how much a day, how much of it its buildings make, what its agreements bring in less what
 * they send out (resting the mouse on it says what really came and went of late), and what that leaves over or short.
 */
const SupplyList = ({ supply }: SupplyListProps) => {

  // What it only makes is no matter of whether it has enough.
  const used = supply.filter((s) => s.uses > 0);
  if (used.length === 0) {
    return <div className="text-muted-foreground">Uses nothing</div>;
  }

  return (
    <div className="grid grid-cols-[1fr_auto_auto_auto_auto] gap-x-4 gap-y-0.5 text-right tabular-nums">
      <span className={`col-start-2 ${HEAD}`}>uses</span>
      <span className={HEAD}>makes</span>
      <span className={HEAD}>trade</span>
      <span className={HEAD}>balance</span>
      {used.map((s) => {
        const balance = Math.round(supplyHas(s) - s.uses);
        const trade = s.imports - s.exports;
        const traded = s.imports > 0 || s.exports > 0;
        return (
          <div key={s.id} className="col-span-5 grid grid-cols-subgrid">
            <span className="text-left font-semibold">{s.name}</span>
            <span>{formatNumber(s.uses)}</span>
            <span>{s.makes > 0 ? formatNumber(s.makes) : "–"}</span>
            <span title={traded ? describeTrade(s) : undefined} className={traded ? "cursor-help" : undefined}>
              {traded ? formatChange(trade) : "–"}
            </span>
            <span className={`font-semibold ${balanceColor(balance)}`}>{formatChange(balance)}</span>
          </div>
        );
      })}
    </div>
  );
};

export default SupplyList;
