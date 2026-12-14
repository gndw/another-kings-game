import type { SupplyView } from "@/types";
import { formatNumber } from "@/utils/format";
import { supplyVerdict } from "@/utils/settlement";

interface SupplyListProps {
  supply: SupplyView[];
}

const HEAD = "text-[10px] text-muted-foreground";

/** Each good a town uses: how much a day, how much of it its buildings make, and whether that is enough. */
const SupplyList = ({ supply }: SupplyListProps) => {

  // What it only makes is no matter of whether it has enough.
  const used = supply.filter((s) => s.uses > 0);
  if (used.length === 0) {
    return <div className="text-muted-foreground">Uses nothing</div>;
  }

  return (
    <div className="grid grid-cols-[1fr_auto_auto_auto] gap-x-4 gap-y-0.5 text-right tabular-nums">
      <span className={`col-start-2 ${HEAD}`}>uses</span>
      <span className={HEAD}>makes</span>
      <span />
      {used.map((s) => {
        const verdict = supplyVerdict(s);
        return (
          <div key={s.id} className="col-span-4 grid grid-cols-subgrid">
            <span className="text-left font-semibold">{s.name}</span>
            <span>{formatNumber(s.uses)}</span>
            <span>{s.makes > 0 ? formatNumber(s.makes) : "–"}</span>
            <span className={verdict === "short" ? "font-semibold" : "text-muted-foreground"}>{verdict}</span>
          </div>
        );
      })}
    </div>
  );
};

export default SupplyList;
