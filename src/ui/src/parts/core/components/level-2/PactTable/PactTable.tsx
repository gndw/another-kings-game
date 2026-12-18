import { Button } from "@/parts/core/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/parts/core/components/ui/table";
import type { MoneyView, PartnerView } from "@/types";
import { formatNumber } from "@/utils/format";

interface PactTableProps {
  partners: PartnerView[];
  onSetPact: (kingdomId: string, on: boolean) => void;
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const money = (m: MoneyView | null) => (m ? `${formatNumber(Math.round(m.amount))} ${m.name.toLowerCase()}` : "–");

const PactTable = ({ partners, onSetPact }: PactTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={HEAD}>Kingdom</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Bought from</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Sold to</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Pact</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {partners.map((p) => (
            <TableRow key={p.id}>
              <TableCell className="font-semibold">{p.name}</TableCell>
              <TableCell className="text-right tabular-nums">{money(p.bought)}</TableCell>
              <TableCell className="text-right tabular-nums">{money(p.sold)}</TableCell>
              <TableCell className="text-right">
                <Button variant={p.pact ? "secondary" : "outline"} size="xs" className="text-xs" aria-pressed={p.pact} onClick={() => onSetPact(p.id, !p.pact)}>
                  {p.pact ? "trading" : "no pact"}
                </Button>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default PactTable;
