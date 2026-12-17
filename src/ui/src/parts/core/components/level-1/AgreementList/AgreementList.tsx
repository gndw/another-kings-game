import { ChevronRightIcon } from "lucide-react";
import type { AgreementView } from "@/types";
import { formatNumber } from "@/utils/format";
import { agreementTitle, isBehind, shortfallText } from "@/utils/trade";
import WarningText from "../WarningText/WarningText";

interface AgreementListProps {
  agreements: AgreementView[];
  settlementId: string;
  emptyText?: string;
  onOpen: (agreement: AgreementView) => void;
}

const AgreementList = ({ agreements, settlementId, emptyText = "No agreements. Add one from a town above.", onOpen }: AgreementListProps) => {

  if (agreements.length === 0) {
    return <div className="text-muted-foreground">{emptyText}</div>;
  }

  const sorted = [...agreements].sort((a, b) => Number(a.from.id === settlementId) - Number(b.from.id === settlementId));

  return (
    <ul className="flex flex-col gap-1 tabular-nums">
      {sorted.map((a) => {
        const { good, how, town } = agreementTitle(a, settlementId);
        return (
          <li key={a.id}>
            <button
              type="button"
              className="group flex w-full cursor-pointer flex-col gap-0.5 rounded-sm px-1.5 py-1 text-left hover:bg-muted"
              aria-label={`Open the contract: ${good} ${how} ${town}`}
              onClick={() => onOpen(a)}
            >
              <span className="flex w-full items-center justify-between gap-2">
                <span className="font-semibold">
                  {good} <span className="font-normal text-muted-foreground">{how}</span> {town}
                </span>
                <span className="flex items-center gap-1 font-semibold">
                  {a.once ? `${formatNumber(a.once.delivered)} / ${formatNumber(a.once.amount)}` : formatNumber(a.rate)}
                  <ChevronRightIcon className="size-3 text-muted-foreground group-hover:text-foreground" />
                </span>
              </span>
              {a.once ? (
                isBehind(a) ? (
                  <WarningText>One shipment: {shortfallText(a)}</WarningText>
                ) : (
                  <span className="text-muted-foreground">One shipment · {shortfallText(a)}</span>
                )
              ) : isBehind(a) ? (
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
