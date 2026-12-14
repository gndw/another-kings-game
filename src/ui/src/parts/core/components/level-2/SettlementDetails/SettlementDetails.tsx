import type { ActionLogEntryView, BuildingStatsView, BuildingView, ConvoyView, LandGroundView, SettlementRowView } from "@/types";
import { formatNumber, formatPeriod } from "@/utils/format";
import { roadTraffic } from "@/utils/convoys";
import { settlementWarnings, storeRows } from "@/utils/settlement";
import ActionLogList from "../../level-1/ActionLogList/ActionLogList";
import BuildingList from "../../level-1/BuildingList/BuildingList";
import CartSummary from "../../level-1/CartSummary/CartSummary";
import GroundList from "../../level-1/GroundList/GroundList";
import HouseholdCard from "../../level-1/HouseholdCard/HouseholdCard";
import Section from "../../level-1/Section/Section";
import StoreList from "../../level-1/StoreList/StoreList";
import SupplyList from "../../level-1/SupplyList/SupplyList";
import TrafficList from "../../level-1/TrafficList/TrafficList";
import WarningList from "../../level-1/WarningList/WarningList";

interface SettlementDetailsProps {
  settlement: SettlementRowView;
  /** The grounds of its land; null while loading. */
  grounds: LandGroundView[] | null;
  /** What its buildings did over the chosen time range; null while loading. */
  buildingStats: BuildingStatsView[] | null;
  /** The carts on the road between towns. */
  convoys: ConvoyView[];
  /** What happened there, newest first; null while loading. */
  actionLog: ActionLogEntryView[] | null;
}

/** Where a building goes in the list: the steward's office, the carts and storehouses first, then the rest in the settlement's order. */
const rank = (b: BuildingView) => (b.treasury !== null ? 0 : b.carts ? 1 : b.capacity !== null ? 2 : 3);

/** One column of the page, on a card; its first section needs no line above it. */
const COLUMN = "flex min-w-0 flex-col gap-4 rounded-sm border bg-card p-4 [&>section:first-child]:border-t-0 [&>section:first-child]:pt-0";

/** Everything about a settlement, in three columns: the town, its buildings, and what happened. */
const SettlementDetails = ({ settlement, grounds, buildingStats, convoys, actionLog }: SettlementDetailsProps) => {

  const period = formatPeriod(buildingStats);
  const warnings = settlementWarnings(settlement, buildingStats, convoys);

  return (
    <div className="grid items-start gap-4 text-xs lg:grid-cols-3">
      <div className={COLUMN}>
        {warnings.length > 0 && (
          <Section title="Notice">
            <WarningList warnings={warnings} />
          </Section>
        )}
        <Section title="Households">
          <HouseholdCard households={settlement.households} />
        </Section>
        <Section title="Supply · a day">
          <SupplyList supply={settlement.supply} />
        </Section>
        <Section title="Carts · today">
          <CartSummary carts={settlement.buildings.find((b) => b.carts !== null)?.carts ?? null} />
        </Section>
        <Section title="On the road">
          <TrafficList traffic={roadTraffic(convoys, settlement.id)} />
        </Section>
        <Section title={`Stores · ${period}`} aside={`${formatNumber(settlement.stockpile.used)} / ${formatNumber(settlement.stockpile.capacity)}`}>
          <StoreList rows={storeRows(settlement, buildingStats)} />
        </Section>
        {grounds && (
          <Section title="Land">
            <GroundList grounds={grounds} />
          </Section>
        )}
      </div>
      <div className={COLUMN}>
        <Section title={`Buildings · ${period}`}>
          <BuildingList buildings={[...settlement.buildings].sort((a, b) => rank(a) - rank(b))} stats={buildingStats} />
        </Section>
      </div>
      <div className={COLUMN}>
        <Section title="Log">
          {actionLog && <ActionLogList entries={actionLog} />}
        </Section>
      </div>
    </div>
  );
};

export default SettlementDetails;
