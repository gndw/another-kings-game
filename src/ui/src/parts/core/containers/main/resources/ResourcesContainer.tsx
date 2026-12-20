import { useState } from "react";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { useTownStock } from "@/hooks/useTownStock";
import { setTownStock } from "@/services/sim-service";
import { formatDays, formatNumber } from "@/utils/format";
import { coverDays } from "@/utils/stock";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import ResourceTabs from "../../../components/level-1/ResourceTabs/ResourceTabs";
import TimeRangeFilter from "../../../components/level-1/TimeRangeFilter/TimeRangeFilter";
import WarningText from "../../../components/level-1/WarningText/WarningText";
import StockBoard from "../../../components/level-2/StockBoard/StockBoard";
import LoadStatusContainer from "../../LoadStatusContainer";

interface ResourcesContainerProps {
  settlementId: string | null;
}

const ResourcesContainer = ({ settlementId }: ResourcesContainerProps) => {

  const [resourceId, setResourceId] = useState("");
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const [changes, setChanges] = useState(0);
  const view = useTownStock(settlementId, resourceId, timeRange.days, changes);

  if (!settlementId) {
    return (
      <PageTemplate top={<PageTitle title="Resources" subtitle="Pick a town in the sidebar" />}>
        <p className="text-xs text-muted-foreground">Open a kingdom under Resources in the sidebar and pick one of its towns.</p>
      </PageTemplate>
    );
  }
  if (!view) {
    return <LoadStatusContainer what="resources" error={null} />;
  }

  const period = view.days === 0 ? "so far" : `in the last ${formatDays(view.days)}`;
  const cover = coverDays(view.held, view.needADay);

  return (
    <PageTemplate
      top={
        <div className="flex flex-col gap-3">
          <div className="flex items-center gap-4">
            <PageTitle title={view.name} subtitle={`${view.resource.name} · ${view.kingdom?.name ?? "no kingdom"}`} />
            <TimeRangeFilter value={timeRange} onChange={setTimeRange} />
          </div>
          <ResourceTabs resources={view.resources} selectedId={view.resource.id} onSelect={setResourceId} />
        </div>
      }
    >
      <div className="flex flex-col gap-4 text-xs">
        <p className="text-muted-foreground tabular-nums">
          {formatNumber(view.held)} held · {formatNumber(view.needADay)} needed a day
          {cover !== null && ` · ${formatDays(cover)}`} · made {formatNumber(view.made)} and used {formatNumber(view.used)} {period}
        </p>
        {!view.trades && <WarningText>No working Trading Hall: this town neither sends nor gets goods.</WarningText>}
        <StockBoard view={view} period={period} editable onChangePlan={(plan) => setTownStock(view.id, view.resource.id, plan).then(() => setChanges((n) => n + 1))} />
      </div>
    </PageTemplate>
  );
};

export default ResourcesContainer;
