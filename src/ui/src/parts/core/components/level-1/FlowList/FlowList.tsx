import type { FlowLineView } from "@/types";
import { formatDays, formatNumber } from "@/utils/format";

interface FlowListProps {
  title: string;
  lines: FlowLineView[];
  period: string;
  empty: string;
}

const harvestNote = (line: FlowLineView): string | null => {
  if (line.harvesting) return "harvesting now";
  if (line.harvestIn === null) return null;
  return line.harvestIn === 0 ? "harvest today" : `harvest in ${formatDays(line.harvestIn)}`;
};

const FlowList = ({ title, lines, period, empty }: FlowListProps) => {

  const rows = lines.map((l) => ({ key: l.name, name: l.count > 1 ? `${l.name} ×${formatNumber(l.count)}` : l.name, amount: l.amount, note: harvestNote(l) }));
  const total = rows.reduce((sum, r) => sum + r.amount, 0);

  return (
    <div className="flex flex-col gap-1 rounded-sm border bg-card p-1.5">
      <div className="flex items-baseline justify-between gap-2">
        <h4 className="text-[10px] tracking-[0.15em] text-muted-foreground uppercase">{title}</h4>
        <span className="text-muted-foreground tabular-nums">
          {formatNumber(total)} {period}
        </span>
      </div>
      {rows.length === 0 && <p className="text-muted-foreground">{empty}</p>}
      {rows.map((r) => (
        <div key={r.key} className="flex items-baseline justify-between gap-2">
          <span className="min-w-0 truncate">
            {r.name}
            {r.note && <span className="ml-1.5 text-muted-foreground">{r.note}</span>}
          </span>
          <span className="shrink-0 tabular-nums">{formatNumber(r.amount)}</span>
        </div>
      ))}
    </div>
  );
};

export default FlowList;
