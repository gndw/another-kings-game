import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/parts/core/components/ui/table";
import type { SettlementRowView } from "@/types";
import TerrainTag from "../../level-1/TerrainTag/TerrainTag";

interface SettlementTableProps {
  settlements: SettlementRowView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const SettlementTable = ({ settlements }: SettlementTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={`w-12 text-right ${HEAD}`}>#</TableHead>
            <TableHead className={HEAD}>Name</TableHead>
            <TableHead className={HEAD}>Land</TableHead>
            <TableHead className={HEAD}>Terrain</TableHead>
            <TableHead className={HEAD}>Id</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {settlements.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={5} className="py-6 text-center text-muted-foreground">No settlements.</TableCell>
            </TableRow>
          )}
          {settlements.map((s, i) => (
            <TableRow key={s.id}>
              <TableCell className="text-right text-muted-foreground tabular-nums">{i + 1}</TableCell>
              <TableCell className="font-semibold">{s.name}</TableCell>
              <TableCell>{s.landName}</TableCell>
              <TableCell><TerrainTag terrain={s.landTerrain} /></TableCell>
              <TableCell className="text-xs text-muted-foreground">{s.id}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default SettlementTable;
