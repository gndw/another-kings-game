import { XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import { Separator } from "@/parts/core/components/ui/separator";
import type { LandView, SettlementRowView, SettlementView } from "@/types";
import SettlementCard from "../../level-1/SettlementCard/SettlementCard";
import GroundList from "../../level-1/GroundList/GroundList";
import BuildingList from "../../level-1/BuildingList/BuildingList";
import StockpileCard from "../../level-1/StockpileCard/StockpileCard";

interface LandPanelProps {
  land: LandView;
  settlement: SettlementView | null;
  /** Its buildings and stockpile, kept current month by month; null while loading. */
  settlementState: SettlementRowView | null;
  onClose: () => void;
}

const LandPanel = ({ land, settlement, settlementState, onClose }: LandPanelProps) => {

  return (
    <Card className="w-[280px] gap-3 rounded-sm border bg-card text-sm shadow-[0_8px_24px_rgba(0,0,0,0.12)] ring-0">
      <CardHeader>
        <CardTitle className="text-base font-semibold tracking-wider uppercase">{land.name}</CardTitle>
        <CardAction>
          <Button variant="ghost" size="icon-sm" onClick={onClose} aria-label="Close">
            <XIcon />
          </Button>
        </CardAction>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <div>
          <h3 className="font-heading text-[11px] tracking-[0.2em] text-muted-foreground uppercase">Settlement</h3>
          <Separator className="mt-1 mb-2" />
          <SettlementCard settlement={settlement} />
        </div>
        {settlementState && (
          <>
            <div>
              <h3 className="font-heading text-[11px] tracking-[0.2em] text-muted-foreground uppercase">Stockpile</h3>
              <Separator className="mt-1 mb-2" />
              <StockpileCard stockpile={settlementState.stockpile} />
            </div>
            <div>
              <h3 className="font-heading text-[11px] tracking-[0.2em] text-muted-foreground uppercase">Buildings</h3>
              <Separator className="mt-1 mb-2" />
              <BuildingList buildings={settlementState.buildings} />
            </div>
          </>
        )}
        <div>
          <h3 className="font-heading text-[11px] tracking-[0.2em] text-muted-foreground uppercase">Grounds</h3>
          <Separator className="mt-1 mb-2" />
          <GroundList grounds={land.grounds} />
        </div>
      </CardContent>
    </Card>
  );
};

export default LandPanel;
