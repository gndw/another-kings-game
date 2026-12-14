import { useState } from "react";
import { HoverCard, HoverCardContent, HoverCardTrigger } from "@/parts/core/components/ui/hover-card";
import type { BuildingStatsView, SettlementRowView } from "@/types";
import { formatNumber } from "@/utils/format";
import { buildingStatus } from "@/utils/settlement";
import BuildingCard from "../BuildingCard/BuildingCard";

/** How long the mouse rests on a building before its card opens, and how long it may be away before it closes, in ms. */
const OPEN_DELAY = 250;
const CLOSE_DELAY = 250;

interface BuildingSummaryProps {
  settlement: SettlementRowView;
  /** What each building did over the last week; null while loading. */
  stats: BuildingStatsView[] | null;
  /** Order more of a building. */
  onBuild: (kindId: string, count: number) => void;
}

/** The buildings that store, make, move or trade something, one line each with what to notice about it; problems stand out. Those the player can build more of open a card beside the panel when pointed at or clicked. */
const BuildingSummary = ({ settlement, stats, onBuild }: BuildingSummaryProps) => {

  // The kind whose card is open.
  const [openKind, setOpenKind] = useState<string | null>(null);
  const shown = settlement.buildings.filter((b) => b.stockpile || b.production || b.market || b.retails || b.carts);
  if (shown.length === 0) {
    return <div className="text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {shown.map((b) => {
        const s = stats?.find((s) => s.kindId === b.kind.id) ?? null;
        const status = buildingStatus(b, settlement, s);
        const line = (
          <>
            <span className="shrink-0">
              <span className="font-semibold">{b.kind.name}</span>
              {b.enabled && s?.efficiency != null && ` (${Math.round(s.efficiency * 100)}%)`}
              {(b.count > 1 || b.sites.length > 0) && <span className="text-muted-foreground"> ×{formatNumber(b.count)}</span>}
              {b.sites.length > 0 && <span className="text-muted-foreground" title="being built"> +{b.sites.length}</span>}
            </span>
            <span className={`text-right ${status.isProblem ? "font-semibold" : "text-muted-foreground"}`}>{status.text}</span>
          </>
        );
        const layout = "flex items-baseline justify-between gap-3";
        if (!b.construction) {
          return <li key={b.kind.id} className={layout}>{line}</li>;
        }
        return (
          <li key={b.kind.id}>
            <HoverCard
              open={openKind === b.kind.id}
              onOpenChange={(isOpen) => setOpenKind((now) => (isOpen ? b.kind.id : now === b.kind.id ? null : now))}
              openDelay={OPEN_DELAY}
              closeDelay={CLOSE_DELAY}
            >
              <HoverCardTrigger asChild>
                <button
                  type="button"
                  className={`${layout} -mx-1.5 w-[calc(100%+0.75rem)] cursor-pointer rounded-sm px-1.5 text-left transition-colors hover:bg-accent focus-visible:bg-accent focus-visible:outline-none data-[state=open]:bg-accent`}
                  onClick={() => setOpenKind(b.kind.id)}
                >
                  {line}
                </button>
              </HoverCardTrigger>
              {/* Beside the panel, past its padding. */}
              <HoverCardContent side="left" align="start" sideOffset={16} collisionPadding={12} className="w-[340px] rounded-sm p-3">
                <BuildingCard building={b} settlement={settlement} onBuild={(count) => onBuild(b.kind.id, count)} />
              </HoverCardContent>
            </HoverCard>
          </li>
        );
      })}
    </ul>
  );
};

export default BuildingSummary;
