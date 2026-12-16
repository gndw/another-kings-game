import { FlagIcon, XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/parts/core/components/ui/table";
import type { AgreementView } from "@/types";
import { formatCoins, formatNumber } from "@/utils/format";
import { isBehind, shortfallText } from "@/utils/trade";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";
import WarningText from "../../level-1/WarningText/WarningText";

interface AgreementTableProps {
  agreements: AgreementView[];
  /** The most a day can be set to. */
  maxRate: number;
  onSetRate: (agreementId: string, rate: number) => void;
  onEnd: (agreementId: string) => void;
}

const HEAD = "text-[11px] tracking-[0.15em] text-muted-foreground uppercase";

/**
 * Every agreement: which town sends which good to which, how much a day (to change), what came of late, what wagons
 * carry and what is still owed, what it costs between two kingdoms, and how it is doing.
 */
const AgreementTable = ({ agreements, maxRate, onSetRate, onEnd }: AgreementTableProps) => {

  return (
    <div className="rounded-sm border bg-card">
      <Table>
        <TableHeader>
          <TableRow className="hover:bg-transparent">
            <TableHead className={HEAD}>Good</TableHead>
            <TableHead className={HEAD}>From</TableHead>
            <TableHead className={HEAD}>To</TableHead>
            <TableHead className={HEAD}>Agreed a day</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Came a day</TableHead>
            <TableHead className={`text-right ${HEAD}`}>On wagons</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Owed</TableHead>
            <TableHead className={`text-right ${HEAD}`}>Cost a day</TableHead>
            <TableHead className={HEAD}>How it goes</TableHead>
            <TableHead />
          </TableRow>
        </TableHeader>
        <TableBody>
          {agreements.length === 0 && (
            <TableRow className="hover:bg-transparent">
              <TableCell colSpan={10} className="py-6 text-center text-muted-foreground">No agreements yet.</TableCell>
            </TableRow>
          )}
          {agreements.map((a) => (
            <TableRow key={a.id}>
              <TableCell className="font-semibold">{a.resource.name}</TableCell>
              <TableCell>{a.from.name}</TableCell>
              <TableCell>
                {a.export ? `${a.to.name}'s port, to export` : a.to.name}
                {a.costADay !== null && (
                  <span title="Another kingdom" aria-label="Another kingdom" className="ml-1 inline-flex align-[-1px] text-muted-foreground">
                    <FlagIcon className="size-3" />
                  </span>
                )}
              </TableCell>
              <TableCell>
                {a.once ? (
                  <span className="tabular-nums">once: {formatNumber(a.once.delivered)} of {formatNumber(a.once.amount)} came</span>
                ) : (
                  <NumberStepper label={`${a.resource.name} a day`} value={a.rate} min={1} max={maxRate} step={10} onChange={(rate) => onSetRate(a.id, rate)} />
                )}
              </TableCell>
              <TableCell className="text-right tabular-nums">{a.once ? "–" : formatNumber(Math.round(a.deliveredADay))}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(a.inTransit)}</TableCell>
              <TableCell className="text-right tabular-nums">{formatNumber(a.owed)}</TableCell>
              <TableCell className="text-right tabular-nums">{a.costADay === null ? "–" : formatCoins(a.costADay)}</TableCell>
              <TableCell className="text-xs">
                {isBehind(a) ? <WarningText>{shortfallText(a)}</WarningText> : <span className="text-muted-foreground">{shortfallText(a)}</span>}
              </TableCell>
              <TableCell>
                <Button variant="ghost" size="icon-xs" title={a.once ? "Cancel the shipment" : "End the agreement"} aria-label={`End: ${a.resource.name} from ${a.from.name} to ${a.to.name}`} onClick={() => onEnd(a.id)}>
                  <XIcon />
                </Button>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
};

export default AgreementTable;
