import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/parts/core/components/ui/table";
import { Badge } from "@/parts/core/components/ui/badge";
import { balanceColor, formatChange, formatNumber } from "@/utils/format";
import { migrationNet } from "@/utils/migration";
import type { BuildingView, SettlementRowView } from "@/types";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

interface SettlementTableProps {
  settlements: SettlementRowView[];
  onOpen: (settlementId: string) => void;
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const describeBuilding = (b: BuildingView, buildings: BuildingView[]): string => {
  const isParent = buildings.some((c) => c.managedBy === b.kind.id);
  return `${b.kind.name}${!isParent && b.count > 1 ? ` ×${formatNumber(b.count)}` : ""}`;
};

const SettlementTable = ({ settlements, onOpen }: SettlementTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={`w-12 text-right ${HEAD}`}>#</TableHead>
            <TableHead className={HEAD}>Name</TableHead>
            <TableHead className={HEAD}>Land</TableHead>
            <TableHead className={HEAD}>Kingdom</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Households</TableHead>
            <TableHead className={`text-right ${HEAD}`}>People</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Moved · 30 days</TableHead>
            <TableHead className={HEAD}>Buildings</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Stockpile</TableHead>
            <TableHead className={HEAD}>Id</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {settlements.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={10} className="py-6 text-center text-muted-foreground">No settlements.</TableCell>
            </TableRow>
          )}
          {settlements.map((s, i) => (
            <TableRow key={s.id} className="cursor-pointer" onClick={() => onOpen(s.id)}>
              <TableCell className="text-right text-muted-foreground tabular-nums">{i + 1}</TableCell>
              <TableCell className="font-semibold">
                <span className="inline-flex items-center gap-2">
                  <button type="button" className="cursor-pointer font-semibold hover:underline">{s.name}</button>
                  {s.isCapital && <Badge variant="outline" className="h-5 px-1.5 text-[10px] tracking-[0.15em] uppercase">Capital</Badge>}
                </span>
              </TableCell>
              <TableCell>{s.landName}</TableCell>
              <TableCell className={s.kingdom ? "" : "text-muted-foreground"}>{s.kingdom?.name ?? "Unclaimed"}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(s.households.count)}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(s.households.people)}</TableCell>
              <HoverInfo text={`Came: ${formatNumber(s.households.migration.arrived)}\nLeft: ${formatNumber(s.households.migration.left)}`}>
                <TableCell className={`text-right tabular-nums ${balanceColor(migrationNet(s.households.migration))}`}>
                  {formatChange(migrationNet(s.households.migration))}
                </TableCell>
              </HoverInfo>
              <TableCell className={s.buildings.length ? "text-xs" : "text-muted-foreground"}>
                {s.buildings.length ? s.buildings.filter((b) => b.managedBy === null).map((b) => describeBuilding(b, s.buildings)).join(" · ") : "—"}
              </TableCell>
              <HoverInfo text={s.stockpile.goods.map((g) => `${g.name} ${formatNumber(g.amount)}`).join(", ")}>
                <TableCell className="text-right text-xs tabular-nums">
                  {formatNumber(s.stockpile.used)} / {formatNumber(s.stockpile.capacity)}
                </TableCell>
              </HoverInfo>
              <TableCell className="text-xs text-muted-foreground">{s.id}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default SettlementTable;
