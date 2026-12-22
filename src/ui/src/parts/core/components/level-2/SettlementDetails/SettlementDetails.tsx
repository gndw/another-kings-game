import type { ActionLogEntryView, BuildingStatsView, BuildingView, LandGroundView, MigrationView, SettlementRowView } from "@/types";
import { formatNumber, formatPeriod } from "@/utils/format";
import { settlementWarnings, storeRows, subBuildingsOf } from "@/utils/settlement";
import ActionLogList from "../../level-1/ActionLogList/ActionLogList";
import BuildingList from "../../level-1/BuildingList/BuildingList";
import GroundList from "../../level-1/GroundList/GroundList";
import HouseholdCard from "../../level-1/HouseholdCard/HouseholdCard";
import MigrationList from "../../level-1/MigrationList/MigrationList";
import Section from "../../level-1/Section/Section";
import StoreList from "../../level-1/StoreList/StoreList";
import SupplyList from "../../level-1/SupplyList/SupplyList";
import WarningList from "../../level-1/WarningList/WarningList";

interface SettlementDetailsProps {
  settlement: SettlementRowView;
  grounds: LandGroundView[] | null;
  buildingStats: BuildingStatsView[] | null;
  actionLog: ActionLogEntryView[] | null;
  migration: MigrationView | null;
}

const rank = (b: BuildingView, buildings: BuildingView[]) =>
  b.treasury !== null ? 0 : [b, ...subBuildingsOf(b, buildings)].some((part) => part.capacity !== null) ? 1 : 2;

const COLUMN = "flex min-w-0 flex-col gap-4 rounded-sm border bg-card p-4 [&>section:first-child]:border-t-0 [&>section:first-child]:pt-0";

const SettlementDetails = ({ settlement, grounds, buildingStats, actionLog, migration }: SettlementDetailsProps) => {

  const period = formatPeriod(buildingStats);
  const warnings = settlementWarnings(settlement, buildingStats);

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
        {migration && (
          <Section title={`Migration · ${formatNumber(migration.days)} day${migration.days === 1 ? "" : "s"}`}>
            <MigrationList migration={migration} />
          </Section>
        )}
        <Section title="Supply · a day">
          <SupplyList supply={settlement.supply} />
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
          <BuildingList buildings={[...settlement.buildings].sort((a, b) => rank(a, settlement.buildings) - rank(b, settlement.buildings))} stats={buildingStats} />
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
