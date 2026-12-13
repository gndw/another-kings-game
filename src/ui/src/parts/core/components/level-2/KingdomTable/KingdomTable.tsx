import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/parts/core/components/ui/table";
import type { KingdomRowView } from "@/types";
import { formatAmounts } from "@/utils/format";
import CoinAmounts from "../../level-1/CoinAmounts/CoinAmounts";

interface KingdomTableProps {
  kingdoms: KingdomRowView[];
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

const KingdomTable = ({ kingdoms }: KingdomTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={`w-12 text-right ${HEAD}`}>#</TableHead>
            <TableHead className={HEAD}>Name</TableHead>
            <TableHead className={HEAD}>Capital</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Lands</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Settlements</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Treasury</TableHead>
            <TableHead className={HEAD}>Offers</TableHead>
            <TableHead className={HEAD}>Wants</TableHead>
            <TableHead className={HEAD}>Id</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {kingdoms.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={9} className="py-6 text-center text-muted-foreground">No kingdoms.</TableCell>
            </TableRow>
          )}
          {kingdoms.map((k, i) => (
            <TableRow key={k.id}>
              <TableCell className="text-right text-muted-foreground tabular-nums">{i + 1}</TableCell>
              <TableCell className="font-semibold">{k.name}</TableCell>
              <TableCell>{k.capitalName}</TableCell>
              <TableCell className="text-right tabular-nums">{k.landCount}</TableCell>
              <TableCell className="text-right tabular-nums">{k.settlementCount}</TableCell>
              <TableCell className="text-right"><CoinAmounts coins={k.treasury} /></TableCell>
              <TableCell className="text-xs whitespace-normal tabular-nums">{k.market ? formatAmounts(k.market.supply) : "—"}</TableCell>
              <TableCell className="text-xs whitespace-normal tabular-nums">{k.market ? formatAmounts(k.market.demand) : "—"}</TableCell>
              <TableCell className="text-xs text-muted-foreground">{k.id}</TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default KingdomTable;
