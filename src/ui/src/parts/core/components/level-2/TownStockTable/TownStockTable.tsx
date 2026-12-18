import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/parts/core/components/ui/table";
import type { TownRulesView } from "@/types";
import { formatNumber } from "@/utils/format";
import { coverDays } from "@/utils/rules";

interface TownStockTableProps {
  towns: TownRulesView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const TownStockTable = ({ towns }: TownStockTableProps) => {

  const total = towns.reduce(
    (t, town) => ({ made: t.made + town.made, used: t.used + town.used, held: t.held + town.held, reserve: t.reserve + town.reserve, needADay: t.needADay + town.needADay }),
    { made: 0, used: 0, held: 0, reserve: 0, needADay: 0 },
  );
  const days = (held: number, need: number) => {
    const d = coverDays(held, need);
    return d === null ? "–" : `${formatNumber(d)}d`;
  };

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={HEAD}>Town</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Made</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Used</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Held</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Reserve</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Lasts</TableHead>
            <TableHead className={HEAD}>Trade</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {towns.map((t) => (
            <TableRow key={t.id}>
              <TableCell className="font-semibold">{t.name}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(t.made)}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(t.used)}</TableCell>
              <TableCell className={`text-right tabular-nums ${t.held < t.reserve ? "font-semibold text-warning-text" : ""}`}>{formatNumber(t.held)}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(t.reserve)}</TableCell>
              <TableCell className="text-right tabular-nums">{days(t.held, t.needADay)}</TableCell>
              <TableCell className="text-muted-foreground">
                {[t.trades ? null : "no Trading Hall", t.overridden ? "own rules" : null].filter(Boolean).join(" · ") || "–"}
              </TableCell>
            </TableRow>
          ))}
          <TableRow className="font-semibold hover:bg-transparent">
            <TableCell>Kingdom</TableCell>
            <TableCell className="text-right tabular-nums">{formatNumber(total.made)}</TableCell>
            <TableCell className="text-right tabular-nums">{formatNumber(total.used)}</TableCell>
            <TableCell className="text-right tabular-nums">{formatNumber(total.held)}</TableCell>
            <TableCell className="text-right tabular-nums">{formatNumber(total.reserve)}</TableCell>
            <TableCell className="text-right tabular-nums">{days(total.held, total.needADay)}</TableCell>
            <TableCell />
          </TableRow>
        </TableBody>
      </Table>
    </div>
  );
};

export default TownStockTable;
