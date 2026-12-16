import { ChevronRightIcon } from "lucide-react";
import type { AgreementView } from "@/types";
import { formatNumber } from "@/utils/format";
import { isBehind, shortfallText } from "@/utils/trade";
import WarningText from "../WarningText/WarningText";

interface AgreementListProps {
  /** The town's agreements, both ways. */
  agreements: AgreementView[];
  /** The town they are seen from. */
  settlementId: string;
  /** Open an agreement's contract, to change or end it there. */
  onOpen: (agreement: AgreementView) => void;
}

/**
 * A town's agreements, the goods coming in first: the good and the other town, how much a day, what came of late, and
 * why it falls behind if it does, in yellow. Each is a button that opens its contract.
 */
const AgreementList = ({ agreements, settlementId, onOpen }: AgreementListProps) => {

  if (agreements.length === 0) {
    return <div className="text-muted-foreground">No agreements. Add one from a town above.</div>;
  }

  const sorted = [...agreements].sort((a, b) => Number(a.from.id === settlementId) - Number(b.from.id === settlementId));

  return (
    <ul className="flex flex-col gap-1 tabular-nums">
      {sorted.map((a) => {
        const isIn = a.to.id === settlementId;
        const other = isIn ? a.from.name : a.to.name;
        return (
          <li key={a.id}>
            <button
              type="button"
              className="group flex w-full cursor-pointer flex-col gap-0.5 rounded-sm px-1.5 py-1 text-left hover:bg-muted"
              aria-label={`Open the contract: ${a.resource.name} ${isIn ? "from" : "to"} ${other}`}
              onClick={() => onOpen(a)}
            >
              <span className="flex w-full items-center justify-between gap-2">
                <span className="font-semibold">
                  {a.resource.name} <span className="font-normal text-muted-foreground">{isIn ? "from" : "to"}</span> {other}
                </span>
                <span className="flex items-center gap-1 font-semibold">
                  {formatNumber(a.rate)}
                  <ChevronRightIcon className="size-3 text-muted-foreground group-hover:text-foreground" />
                </span>
              </span>
              {isBehind(a) ? (
                <WarningText>{formatNumber(Math.round(a.deliveredADay))} a day came: {shortfallText(a)}</WarningText>
              ) : (
                <span className="text-muted-foreground">
                  {formatNumber(Math.round(a.deliveredADay))} a day came of late · {shortfallText(a)}
                </span>
              )}
            </button>
          </li>
        );
      })}
    </ul>
  );
};

export default AgreementList;
