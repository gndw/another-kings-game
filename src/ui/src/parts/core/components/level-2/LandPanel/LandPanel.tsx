import { XIcon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import type { ActionLogEntryView, BuildingView, LandView, SettlementRowView, SettlementView } from "@/types";
import SettlementCard from "../../level-1/SettlementCard/SettlementCard";
import GroundList from "../../level-1/GroundList/GroundList";
import BuildingList from "../../level-1/BuildingList/BuildingList";
import HouseholdCard from "../../level-1/HouseholdCard/HouseholdCard";
import ActionLogList from "../../level-1/ActionLogList/ActionLogList";

interface LandPanelProps {
  land: LandView;
  settlement: SettlementView | null;
  /** Its buildings, with what its storage holds, kept current day by day; null while loading. */
  settlementState: SettlementRowView | null;
  /** What happened on the land, newest first; null while loading. */
  actionLog: ActionLogEntryView[] | null;
  onClose: () => void;
}

const Section = ({ title, children }: { title: string; children: ReactNode }) => (
  <section className="border-t pt-2">
    <h3 className="mb-1.5 font-heading text-[10px] tracking-[0.2em] text-muted-foreground uppercase">{title}</h3>
    {children}
  </section>
);

/** Where a building goes in the panel: the steward, the administration and storehouses first, then the rest in the settlement's order. */
const rank = (b: BuildingView) => (b.stewards ? 0 : b.administers ? 1 : b.capacity !== null ? 2 : 3);

const LandPanel = ({ land, settlement, settlementState, actionLog, onClose }: LandPanelProps) => {

  return (
    <Card className="max-h-[calc(100vh-7rem)] w-[440px] gap-2 overflow-y-auto rounded-sm border bg-card py-3 text-xs shadow-[0_8px_24px_rgba(0,0,0,0.12)] ring-0">
      <CardHeader className="px-3">
        <CardTitle className="text-sm font-semibold tracking-wider uppercase">{land.name}</CardTitle>
        <CardAction>
          <Button variant="ghost" size="icon-xs" onClick={onClose} aria-label="Close">
            <XIcon />
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent className="flex flex-col gap-2.5 px-3">
        <SettlementCard settlement={settlement} />
        {settlementState && (
          <Section title="Households">
            <HouseholdCard households={settlementState.households} />
          </Section>
        )}
        {settlementState && (
          <Section title="Buildings">
            <BuildingList buildings={[...settlementState.buildings].sort((a, b) => rank(a) - rank(b))} />
          </Section>
        )}
        {actionLog && (
          <Section title="Log">
            <div className="max-h-80 overflow-y-auto pr-1">
              <ActionLogList entries={actionLog} />
            </div>
          </Section>
        )}
        <Section title="Grounds">
          <GroundList grounds={land.grounds} />
        </Section>
      </CardContent>
    </Card>
  );
};

export default LandPanel;
