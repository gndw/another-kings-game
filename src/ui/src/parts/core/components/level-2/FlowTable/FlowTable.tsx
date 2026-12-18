import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/parts/core/components/ui/table";
import type { FlowView } from "@/types";
import { formatNumber } from "@/utils/format";
import { FLOW_LABELS } from "@/utils/trade";

interface FlowTableProps {
  flows: FlowView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const FlowTable = ({ flows }: FlowTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={HEAD}>Good</TableHead>
            <TableHead className={HEAD}>From</TableHead>
            <TableHead className={HEAD}>To</TableHead>
            <TableHead className={HEAD}>How</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Amount</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Money</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {flows.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={6} className="py-6 text-center text-muted-foreground">Nothing moved between towns yet.</TableCell>
            </TableRow>
          )}
          {flows.map((f) => (
            <TableRow key={`${f.from.id}>${f.to.id}:${f.resource.id}:${f.how}`}>
              <TableCell className="font-semibold">{f.resource.name}</TableCell>
              <TableCell>{f.how === "overseas" ? `ships at ${f.from.name}` : f.from.name}</TableCell>
              <TableCell>{f.how === "export" ? `port at ${f.to.name}` : f.to.name}</TableCell>
              <TableCell className="text-muted-foreground">{FLOW_LABELS[f.how]}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(f.goods)}</TableCell>
              <TableCell className="text-right tabular-nums">{f.money ? `${formatNumber(Math.round(f.money.amount))} ${f.money.name.toLowerCase()}` : "–"}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default FlowTable;
