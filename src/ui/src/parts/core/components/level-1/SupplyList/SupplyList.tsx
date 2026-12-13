import type { SupplyView } from "@/types";
import { formatNumber } from "@/utils/format";
import { broughtIn, supplyVerdict } from "@/utils/settlement";

interface SupplyListProps {
  supply: SupplyView[];
  /** Also show where what is brought in comes from, and what is sent away. */
  detailed?: boolean;
}

const HEAD = "text-[10px] text-muted-foreground";

const orDash = (n: number) => (n > 0 ? formatNumber(n) : "–");

/** Where the goods that came in are from, and what left; empty if none did. */
const describeTrade = (s: SupplyView): string =>
  [
    s.fromKingdom > 0 && `${formatNumber(s.fromKingdom)} own kingdom`,
    s.fromAbroad > 0 && `${formatNumber(s.fromAbroad)} other kingdoms`,
    s.fromOverseas > 0 && `${formatNumber(s.fromOverseas)} overseas`,
    s.sent > 0 && `${formatNumber(s.sent)} sent out`,
  ]
    .filter(Boolean)
    .join(" · ");

/** Each good a town uses: how much a day, how much of it its buildings make, how much is brought in, and whether that is enough. */
const SupplyList = ({ supply, detailed = false }: SupplyListProps) => {

  if (supply.length === 0) {
    return <div className="text-muted-foreground">Uses nothing</div>;
  }

  return (
    <div className="grid grid-cols-[1fr_auto_auto_auto_auto] gap-x-4 gap-y-0.5 text-right tabular-nums">
      <span className={`col-start-2 ${HEAD}`}>uses</span>
      <span className={HEAD}>makes</span>
      <span className={HEAD}>brought in</span>
      <span />
      {supply.map((s) => {
        const verdict = supplyVerdict(s);
        const trade = detailed ? describeTrade(s) : "";
        return (
          <div key={s.id} className="col-span-5 grid grid-cols-subgrid">
            <span className="text-left font-semibold">{s.name}</span>
            <span>{formatNumber(s.uses)}</span>
            <span>{orDash(s.makes)}</span>
            <span>{orDash(broughtIn(s))}</span>
            <span className={verdict === "short" ? "font-semibold" : "text-muted-foreground"}>{verdict}</span>
            {trade && <span className="col-span-5 text-left text-[10px] text-muted-foreground">{trade}</span>}
          </div>
        );
      })}
    </div>
  );
};

export default SupplyList;
