import type { CSSProperties } from "react";

import type { SupplyView } from "@/types";
import { balanceColor, formatChange, formatNumber } from "@/utils/format";
import { supplyHas } from "@/utils/settlement";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

interface SupplyListProps {
  supply: SupplyView[];
}

const HEAD = "text-[10px] text-muted-foreground";

const describeTrade = (s: SupplyView): string =>
  [
    s.imports > 0 && `In: ${formatNumber(s.imports)} a day over the last 30 days`,
    s.exports > 0 && `Out: ${formatNumber(s.exports)} a day over the last 30 days`,
  ]
    .filter(Boolean)
    .join("\n");

const workStyle = (s: SupplyView): CSSProperties | undefined => {
  const work = s.potential > 0 ? s.makes / s.potential : 1;
  if (work >= 0.99) {
    return undefined;
  }
  const low = Math.min(1, (1 - work) / 0.75);
  return {
    color: `color-mix(in srgb, var(--warning-text) ${Math.round(40 + 60 * low)}%, var(--foreground))`,
    fontWeight: Math.round(500 + 300 * low),
  };
};

const describePotential = (s: SupplyView): string => {
  const work = s.potential > 0 ? Math.round((s.makes / s.potential) * 100) : 0;
  return `At 100%: ${formatNumber(s.potential)} a day\nNow: ${formatNumber(s.makes)} a day, ${work}% of it`;
};

const SupplyList = ({ supply }: SupplyListProps) => {

  const used = supply.filter((s) => s.uses > 0 || s.makes > 0 || s.potential > 0 || s.imports > 0 || s.exports > 0);
  if (used.length === 0) {
    return <div className="text-muted-foreground">Makes and uses nothing</div>;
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
            <span>{s.uses > 0 ? formatNumber(s.uses) : "–"}</span>
            {s.potential > 0 ? (
              <HoverInfo text={describePotential(s)}>
                <span className="cursor-help" style={workStyle(s)}>
                  {formatNumber(s.makes)}
                </span>
              </HoverInfo>
            ) : (
              <span>{s.makes > 0 ? formatNumber(s.makes) : "–"}</span>
            )}
            <HoverInfo text={traded ? describeTrade(s) : null}>
              <span className={traded ? "cursor-help" : undefined}>
                {traded ? formatChange(trade) : "–"}
              </span>
            </HoverInfo>
            <span className={`font-semibold ${balanceColor(balance)}`}>{formatChange(balance)}</span>
          </div>
        );
      })}
    </div>
  );
};

export default SupplyList;
