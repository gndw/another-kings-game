import { ArrowLeftIcon } from "lucide-react";
import { useState } from "react";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { useActionLog } from "@/hooks/useActionLog";
import { useBuildingStats } from "@/hooks/useBuildingStats";
import { useDay } from "@/hooks/useDay";
import { useLoad } from "@/hooks/useLoad";
import { getConvoys, getLands, getSettlements } from "@/services/sim-service";
import { Button } from "@/parts/core/components/ui/button";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import TimeRangeFilter from "../../../components/level-1/TimeRangeFilter/TimeRangeFilter";
import SettlementDetails from "../../../components/level-2/SettlementDetails/SettlementDetails";
import LoadStatusContainer from "../../LoadStatusContainer";

interface SettlementContainerProps {
  settlementId: string;
  /** Back to the list of settlements. */
  onBack: () => void;
}

/** One settlement's page: everything the map's panel leaves out. */
const SettlementContainer = ({ settlementId, onBack }: SettlementContainerProps) => {

  const day = useDay();
  const { data, error } = useLoad(getSettlements, day);
  const convoys = useLoad(getConvoys, day).data ?? [];
  const { data: lands } = useLoad(getLands);
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const buildingStats = useBuildingStats(settlementId, timeRange.days);
  const settlement = data?.find((s) => s.id === settlementId) ?? null;
  const actionLog = useActionLog(settlement?.landId ?? null);

  if (!settlement) {
    return <LoadStatusContainer what="settlement" error={error} />;
  }

  return (
    <PageTemplate
      top={
        <div className="flex items-center gap-4">
          <Button variant="ghost" size="icon-sm" onClick={onBack} aria-label="All settlements" title="All settlements">
            <ArrowLeftIcon />
          </Button>
          <PageTitle title={settlement.name} subtitle={`${settlement.kingdom?.name ?? "Unclaimed"}${settlement.isCapital ? " · capital" : ""}`} />
          <TimeRangeFilter value={timeRange} onChange={setTimeRange} />
        </div>
      }
    >
      <SettlementDetails
        settlement={settlement}
        grounds={lands?.find((l) => l.id === settlement.landId)?.grounds ?? null}
        buildingStats={buildingStats}
        convoys={convoys}
        actionLog={actionLog}
      />
    </PageTemplate>
  );
};

export default SettlementContainer;
