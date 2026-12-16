import type { CSSProperties } from "react";

import type { SupplyView } from "@/types";
import { balanceColor, formatChange, formatNumber } from "@/utils/format";
import { supplyHas } from "@/utils/settlement";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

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
 * How a "makes" number below its full potential looks: the further below, the yellower and bolder, fully so at a
 * quarter of it (about what wretched workers get done). At its potential it looks like the other numbers.
 */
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

/** What resting the mouse on "makes" says: what it would be with every worker there and at full health. */
const describePotential = (s: SupplyView): string => {
  const work = s.potential > 0 ? Math.round((s.makes / s.potential) * 100) : 0;
  return `At 100%: ${formatNumber(s.potential)} a day\nNow: ${formatNumber(s.makes)} a day, ${work}% of it`;
};

/**
 * Each good a town uses: how much a day, how much of it its buildings make (yellower the further below what they would at full work, which resting the mouse on it says), what its agreements bring in less what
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
