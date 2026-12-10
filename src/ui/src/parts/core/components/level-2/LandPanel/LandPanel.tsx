import { XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import { Separator } from "@/parts/core/components/ui/separator";
import type { LandView, SettlementView } from "@/types";
import TerrainTag from "../../level-1/TerrainTag/TerrainTag";
import SettlementCard from "../../level-1/SettlementCard/SettlementCard";

interface LandPanelProps {
  land: LandView;
  settlement: SettlementView | null;
  onClose: () => void;
}

const LandPanel = ({ land, settlement, onClose }: LandPanelProps) => {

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
        <TerrainTag terrain={land.terrain} />
        <div className="mt-2">
          <h3 className="font-heading text-[11px] tracking-[0.2em] text-muted-foreground uppercase">Settlement</h3>
          <Separator className="mt-1 mb-2" />
          <SettlementCard settlement={settlement} />
        </div>
      </CardContent>
    </Card>
  );
};

export default LandPanel;
