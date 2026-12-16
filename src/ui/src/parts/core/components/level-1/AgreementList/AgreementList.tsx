import { XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import type { AgreementView } from "@/types";
import { formatNumber } from "@/utils/format";
import { isBehind, shortfallText } from "@/utils/trade";
import NumberStepper from "../NumberStepper/NumberStepper";
import WarningText from "../WarningText/WarningText";

interface AgreementListProps {
  /** The town's agreements, both ways. */
  agreements: AgreementView[];
  /** The town they are seen from. */
  settlementId: string;
  /** The most a day can be set to. */
  maxRate: number;
  onSetRate: (agreementId: string, rate: number) => void;
  onEnd: (agreementId: string) => void;
  /** Whether the player is typing a rate. */
  onEditing?: (isEditing: boolean) => void;
}

/**
 * A town's agreements, the goods coming in first: the good and the other town, how much a day (to change), what came of
 * late, and why it falls behind if it does, in yellow.
 */
const AgreementList = ({ agreements, settlementId, maxRate, onSetRate, onEnd, onEditing }: AgreementListProps) => {

  if (agreements.length === 0) {
    return <div className="text-muted-foreground">No agreements. Add one from a town above.</div>;
  }

  const sorted = [...agreements].sort((a, b) => Number(a.from.id === settlementId) - Number(b.from.id === settlementId));

  return (
    <ul className="flex flex-col gap-2 tabular-nums">
      {sorted.map((a) => {
        const isIn = a.to.id === settlementId;
        const other = isIn ? a.from.name : a.to.name;
        return (
          <li key={a.id} className="flex flex-col gap-0.5">
            <div className="flex items-center justify-between gap-2">
              <span className="font-semibold">
                {a.resource.name} <span className="font-normal text-muted-foreground">{isIn ? "from" : "to"}</span> {other}
              </span>
              <span className="flex items-center gap-1">
                <NumberStepper label={`${a.resource.name} a day`} value={a.rate} min={1} max={maxRate} step={10} onChange={(rate) => onSetRate(a.id, rate)} onEditing={onEditing} />
                <Button variant="ghost" size="icon-xs" title="End the agreement" aria-label={`End: ${a.resource.name} ${isIn ? "from" : "to"} ${other}`} onClick={() => onEnd(a.id)}>
                  <XIcon />
                </Button>
              </span>
            </div>
            {isBehind(a) ? (
              <WarningText>{formatNumber(Math.round(a.deliveredADay))} a day came: {shortfallText(a)}</WarningText>
            ) : (
              <p className="text-muted-foreground">
                {formatNumber(Math.round(a.deliveredADay))} a day came of late · {shortfallText(a)}
              </p>
            )}
          </li>
        );
      })}
    </ul>
  );
};

export default AgreementList;
