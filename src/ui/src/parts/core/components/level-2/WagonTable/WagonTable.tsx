import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/parts/core/components/ui/table";
import type { WagonView } from "@/types";
import { formatAmounts, formatNumber } from "@/utils/format";
import { wagonFilled, wagonPlace } from "@/utils/trade";

interface WagonTableProps {
  wagons: WagonView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

/** Every wagon: where it is, what it carries, and how full it went on its last trips, so empty ways show. */
const WagonTable = ({ wagons }: WagonTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={HEAD}>Wagon</TableHead>
            <TableHead className={HEAD}>Where</TableHead>
            <TableHead className={HEAD}>Carries</TableHead>
            <TableHead className={HEAD}>Last trips</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Full</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {wagons.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={5} className="py-6 text-center text-muted-foreground">No wagons. Towns keep them in a Carters' Yard.</TableCell>
            </TableRow>
          )}
          {wagons.map((w) => {
            const filled = wagonFilled(w);
            return (
              <TableRow key={w.id}>
                <TableCell className="font-semibold">
                  {w.home.name} #{w.number}
                </TableCell>
                <TableCell>{wagonPlace(w)}</TableCell>
                <TableCell className="tabular-nums">
                  {w.cargo.length === 0 ? <span className="text-muted-foreground">empty</span> : `${formatAmounts(w.cargo)} of ${formatNumber(w.capacity)}`}
                </TableCell>
                <TableCell className="text-xs text-muted-foreground tabular-nums">
                  {w.legs.length === 0
                    ? "none yet"
                    : w.legs
                        .slice(-4)
                        .map((l) => `${l.from} → ${l.to} ${Math.round((l.loaded / w.capacity) * 100)}%`)
                        .join(" · ")}
                </TableCell>
                <TableCell className={`text-right tabular-nums ${filled !== null && filled < 0.5 ? "font-semibold" : ""}`}>
                  {filled === null ? "–" : `${Math.round(filled * 100)}%`}
                </TableCell>
              </TableRow>
            );
          })}
        </TableBody>
      </Table>
    </div>
  );
};

export default WagonTable;
