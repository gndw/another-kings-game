import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/parts/core/components/ui/table";
import type { RouteView } from "@/types";
import { formatNumber } from "@/utils/format";
import { cartsText, modeText, stateText } from "@/utils/stock";

interface RouteTableProps {
  routes: RouteView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const routeName = (r: RouteView): string => {
  switch (r.kind) {
    case "town":
      return `${r.from.name} → ${r.to.name}`;
    case "portSale":
      return `${r.from.name} → port of ${r.to.name}`;
    case "portPurchase":
      return `port of ${r.from.name} → ${r.to.name}`;
  }
};

const RouteTable = ({ routes }: RouteTableProps) => {

  const busy = routes.filter((r) => r.deal.carts.from + r.deal.carts.to > 0 || r.deal.wanted > 0);

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={HEAD}>Route</TableHead>
            <TableHead className={HEAD}>Good</TableHead>
            <TableHead className={HEAD}>Amount</TableHead>
            <TableHead className={HEAD}>State</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Aims a day</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Carts</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Carry a day</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {busy.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={7} className="py-6 text-center text-muted-foreground">No goods carted. Towns agree on trade on the Resources screen.</TableCell>
            </TableRow>
          )}
          {busy.map((r) => (
            <TableRow key={r.id}>
              <TableCell className="font-semibold">{routeName(r)}</TableCell>
              <TableCell>{r.resource.name}</TableCell>
              <TableCell className="text-muted-foreground">{modeText(r.deal.mode, r.kind)}</TableCell>
              <TableCell className="text-muted-foreground">{stateText(r.deal.state)}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(r.deal.wanted)}</TableCell>
              <TableCell className="text-right tabular-nums">{cartsText(r.kind, r.deal.carts)}</TableCell>
              <TableCell className={`text-right tabular-nums ${r.deal.carries < r.deal.wanted ? "font-semibold" : ""}`}>{formatNumber(r.deal.carries)}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default RouteTable;
