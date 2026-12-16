import { AnchorIcon, FlagIcon, PlusIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { formatDays, formatNumber } from "@/utils/format";
import type { TradeGood } from "@/utils/settlement";

interface TradeListProps {
  goods: TradeGood[];
  /** What to say without any goods. */
  emptyText: string;
  /** What to say under a good no other town could trade. */
  noTownsText: string;
  /** What its button draws up with a town, such as "Draw up sending crop to Westhold". */
  draftLabel: (good: string, town: string) => string;
  /** Draw up an agreement to trade a good with a town, to settle how much a day and agree to it. */
  onDraft: (goodId: string, townId: string) => void;
  /** Draw up exporting a good through the port of a town; without it, ports aren't offered. */
  onDraftExport?: (goodId: string, portTownId: string) => void;
}

/**
 * Each good with how much of it there is, and under it the towns to trade it with: how far they are and how much they
 * want or have, and a button to draw up an agreement with them. A flag marks the towns of another kingdom; resting the
 * mouse on it names the kingdom. For a surplus, the nearest port follows, to export it through at a share of its price.
 */
const TradeList = ({ goods, emptyText, noTownsText, draftLabel, onDraft, onDraftExport }: TradeListProps) => {

  if (goods.length === 0) {
    return <div className="text-muted-foreground">{emptyText}</div>;
  }

  return (
    <ul className="flex flex-col gap-2 tabular-nums">
      {goods.map((g) => (
        <li key={g.id}>
          <div className="flex items-baseline justify-between gap-3 font-semibold">
            <span>{g.name}</span>
            <span className="pr-5">{formatNumber(g.amount)}</span>
          </div>
          {g.towns.length === 0 && !(g.port && onDraftExport) && <div className="pl-3 text-muted-foreground">{noTownsText}</div>}
          {g.towns.map((t) => {
            const label = draftLabel(g.name.toLowerCase(), t.name);
            return (
              <div key={t.id} className="flex items-center justify-between gap-3 pl-3">
                <span>
                  {t.name}
                  {t.foreignKingdom !== null && (
                    <span title={t.foreignKingdom} aria-label={`In ${t.foreignKingdom}`} className="ml-1 inline-flex align-[-1px] text-muted-foreground">
                      <FlagIcon className="size-3" />
                    </span>
                  )}
                  <span className="text-muted-foreground"> ({t.daysAway === null ? "no road" : formatDays(t.daysAway)})</span>
                </span>
                <span className="flex items-center gap-1">
                  {formatNumber(t.amount)}
                  <Button
                    variant="ghost"
                    size="icon-xs"
                    className="size-4"
                    disabled={t.daysAway === null}
                    title={label}
                    aria-label={label}
                    onClick={() => onDraft(g.id, t.id)}
                  >
                    <PlusIcon />
                  </Button>
                </span>
              </div>
            );
          })}
          {g.port && onDraftExport && (() => {
            const port = g.port;
            const label = `Draw up exporting ${g.name.toLowerCase()} through ${port.townName}'s port`;
            return (
              <div className="flex items-center justify-between gap-3 pl-3">
                <span>
                  <AnchorIcon className="mr-1 inline size-3 align-[-1px] text-muted-foreground" />
                  Export at {port.townName}
                  <span className="text-muted-foreground"> ({port.daysAway === null ? "no road" : port.daysAway === 0 ? "here" : formatDays(port.daysAway)})</span>
                </span>
                <span className="flex items-center gap-1">
                  <span className="text-muted-foreground">{Math.round(port.buysAt * 100)}% price</span>
                  <Button variant="ghost" size="icon-xs" className="size-4" disabled={port.daysAway === null} title={label} aria-label={label} onClick={() => onDraftExport(g.id, port.townId)}>
                    <PlusIcon />
                  </Button>
                </span>
              </div>
            );
          })()}
        </li>
      ))}
    </ul>
  );
};

export default TradeList;
