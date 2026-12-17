import { ArrowRightIcon, XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import type { BuildingStatsView, LandView, SettlementRowView } from "@/types";
import BuildingSummary from "../../level-1/BuildingSummary/BuildingSummary";
import HouseholdSummary from "../../level-1/HouseholdSummary/HouseholdSummary";
import MoneyBalance from "../../level-1/MoneyBalance/MoneyBalance";
import Section from "../../level-1/Section/Section";
import SupplyList from "../../level-1/SupplyList/SupplyList";
import WarningList from "../../level-1/WarningList/WarningList";

interface LandPanelProps {
  land: LandView;
  settlement: SettlementRowView | null;
  buildingStats: BuildingStatsView[] | null;
  warnings: string[];
  openBuildingId: string | null;
  onEnterBuilding: (kindId: string, top: number) => void;
  onLeaveBuilding: () => void;
  onOpenSettlement: (settlementId: string) => void;
  onClose: () => void;
}

const LandPanel = ({ land, settlement, buildingStats, warnings, openBuildingId, onEnterBuilding, onLeaveBuilding, onOpenSettlement, onClose }: LandPanelProps) => {

  return (
    <Card className="max-h-[calc(100vh-7rem)] w-[440px] gap-2 overflow-y-auto rounded-sm border bg-card py-3 text-xs shadow-[0_8px_24px_rgba(0,0,0,0.12)] ring-0">
      <CardHeader className="px-3">
        <CardTitle className="text-sm font-semibold tracking-wider uppercase">
          {land.name}
        </CardTitle>
        <CardDescription className="text-xs">
          {land.kingdom?.name ?? "Unclaimed"}
          {settlement?.isCapital && " · capital"}
          {!land.settlementId && " · unsettled"}
        </CardDescription>
        <CardAction>
          <Button variant="ghost" size="icon-xs" onClick={onClose} aria-label="Close">
            <XIcon />
          </Button>
        </CardAction>
      </CardHeader>
      {settlement && (
        <CardContent className="flex flex-col gap-2.5 px-3">
          <HouseholdSummary households={settlement.households} />
          {settlement.balance && <MoneyBalance balance={settlement.balance} />}
          <Section title="Balance" aside="a day">
            <SupplyList supply={settlement.supply} />
          </Section>
          <Section title="Buildings">
            <BuildingSummary
              settlement={settlement}
              stats={buildingStats}
              openBuildingId={openBuildingId}
              onEnterBuilding={onEnterBuilding}
              onLeaveBuilding={onLeaveBuilding}
            />
          </Section>
          {warnings.length > 0 && (
            <Section title="Notice">
              <WarningList warnings={warnings} />
            </Section>
          )}
          <Button variant="ghost" size="sm" className="self-end text-xs" onClick={() => onOpenSettlement(settlement.id)}>
            Full details
            <ArrowRightIcon />
          </Button>
        </CardContent>
      )}
    </Card>
  );
};

export default LandPanel;
