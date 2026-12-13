import { ArrowRightIcon, XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import type { TimeRange } from "@/constants/timeRanges";
import type { BuildingStatsView, ConvoyView, LandView, SettlementRowView } from "@/types";
import { formatCoins, formatPeriod } from "@/utils/format";
import { roadTraffic } from "@/utils/convoys";
import { cartage, settlementWarnings } from "@/utils/settlement";
import BuildingSummary from "../../level-1/BuildingSummary/BuildingSummary";
import CartSummary from "../../level-1/CartSummary/CartSummary";
import GroundSummary from "../../level-1/GroundSummary/GroundSummary";
import HouseholdSummary from "../../level-1/HouseholdSummary/HouseholdSummary";
import Section from "../../level-1/Section/Section";
import SupplyList from "../../level-1/SupplyList/SupplyList";
import TimeRangeFilter from "../../level-1/TimeRangeFilter/TimeRangeFilter";
import TrafficList from "../../level-1/TrafficList/TrafficList";
import WarningList from "../../level-1/WarningList/WarningList";

interface LandPanelProps {
  land: LandView;
  /** Its settlement, kept current day by day; null without one or while loading. */
  settlement: SettlementRowView | null;
  /** What its buildings did over `timeRange`; null while loading. */
  buildingStats: BuildingStatsView[] | null;
  /** The carts on the road between towns. */
  convoys: ConvoyView[];
  timeRange: TimeRange;
  onTimeRangeChange: (range: TimeRange) => void;
  onOpenSettlement: (settlementId: string) => void;
  onClose: () => void;
}

/**
 * A land at a glance: is its town doing well, and if not, why? Everything else is on the settlement's
 * page (`SettlementDetails`).
 */
const LandPanel = ({ land, settlement, buildingStats, convoys, timeRange, onTimeRangeChange, onOpenSettlement, onClose }: LandPanelProps) => {

  const period = formatPeriod(buildingStats);
  const treasury = settlement?.buildings.find((b) => b.treasury !== null)?.treasury ?? null;

  return (
    <Card className="max-h-[calc(100vh-7rem)] w-[440px] gap-2 overflow-y-auto rounded-sm border bg-card py-3 text-xs shadow-[0_8px_24px_rgba(0,0,0,0.12)] ring-0">
      <CardHeader className="px-3">
        <CardTitle className="flex items-center gap-3 text-sm font-semibold tracking-wider uppercase">
          {land.name}
          {land.settlementId && <TimeRangeFilter value={timeRange} onChange={onTimeRangeChange} />}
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
      <CardContent className="flex flex-col gap-2.5 px-3">
        {settlement && (
          <>
            <WarningList warnings={settlementWarnings(settlement, buildingStats, convoys)} />
            <HouseholdSummary households={settlement.households} />
            {treasury && <div className="tabular-nums"><span className="font-semibold">Treasury</span> {formatCoins(treasury)}</div>}
            <Section title="Supply · a day">
              <SupplyList supply={settlement.supply} />
            </Section>
            <Section title="Carts · today">
              <CartSummary cartage={cartage(settlement)} />
            </Section>
            <Section title="On the road">
              <TrafficList traffic={roadTraffic(convoys, settlement.id).filter((t) => !t.isExport)} />
            </Section>
            <Section title={`Buildings · ${period}`}>
              <BuildingSummary buildings={settlement.buildings} stats={buildingStats} />
            </Section>
          </>
        )}
        <Section title="Land">
          <GroundSummary grounds={land.grounds} />
        </Section>
        {settlement && (
          <Button variant="ghost" size="sm" className="self-end text-xs" onClick={() => onOpenSettlement(settlement.id)}>
            Full details
            <ArrowRightIcon />
          </Button>
        )}
      </CardContent>
    </Card>
  );
};

export default LandPanel;
