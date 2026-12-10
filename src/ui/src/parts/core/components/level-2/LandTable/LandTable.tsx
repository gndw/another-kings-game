import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/parts/core/components/ui/table";
import type { LandRowView } from "@/types";
import TerrainTag from "../../level-1/TerrainTag/TerrainTag";

interface LandTableProps {
  lands: LandRowView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const LandTable = ({ lands }: LandTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={`w-12 text-right ${HEAD}`}>#</TableHead>
            <TableHead className={HEAD}>Name</TableHead>
            <TableHead className={HEAD}>Terrain</TableHead>
            <TableHead className={HEAD}>Settlement</TableHead>
            <TableHead className={HEAD}>Kingdom</TableHead>
            <TableHead className={HEAD}>Id</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {lands.map((land, i) => (
            <TableRow key={land.id}>
              <TableCell className="text-right text-muted-foreground tabular-nums">{i + 1}</TableCell>
              <TableCell className="font-semibold">{land.name}</TableCell>
              <TableCell><TerrainTag terrain={land.terrain} /></TableCell>
              <TableCell className={land.settlementName ? "" : "text-muted-foreground"}>{land.settlementName ?? "—"}</TableCell>
              <TableCell className={land.kingdom ? "" : "text-muted-foreground"}>{land.kingdom?.name ?? "Unclaimed"}</TableCell>
              <TableCell className="text-xs text-muted-foreground">{land.id}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default LandTable;
