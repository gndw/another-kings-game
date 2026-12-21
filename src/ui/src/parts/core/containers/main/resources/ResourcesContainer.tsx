import { useState } from "react";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { useAgreement } from "@/hooks/useAgreement";
import { useTownStocks } from "@/hooks/useTownStocks";
import { setAgreement, setTownStock } from "@/services/sim-service";
import type { AgreementRequest } from "@/types";
import { formatDays, formatNumber } from "@/utils/format";
import { coverDays } from "@/utils/stock";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import ResourceTabs from "../../../components/level-1/ResourceTabs/ResourceTabs";
import TimeRangeFilter from "../../../components/level-1/TimeRangeFilter/TimeRangeFilter";
import WarningText from "../../../components/level-1/WarningText/WarningText";
import AgreementDialog from "../../../components/level-2/AgreementDialog/AgreementDialog";
import StockBoard from "../../../components/level-2/StockBoard/StockBoard";
import LoadStatusContainer from "../../LoadStatusContainer";

interface ResourcesContainerProps {
  settlementId: string | null;
}

const ALL = "all";

const ResourcesContainer = ({ settlementId }: ResourcesContainerProps) => {

  const [filter, setFilter] = useState(ALL);
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const [changes, setChanges] = useState(0);
  const views = useTownStocks(settlementId, timeRange.days, changes);
  const [request, setRequest] = useState<AgreementRequest | null>(null);
  const agreement = useAgreement(request);

  if (!settlementId) {
    return (
      <PageTemplate top={<PageTitle title="Resources" subtitle="Pick a town in the sidebar" />}>
        <p className="text-xs text-muted-foreground">Open a kingdom under Resources in the sidebar and pick one of its towns.</p>
      </PageTemplate>
    );
  }
  if (!views) {
    return <LoadStatusContainer what="resources" error={null} />;
  }

  const first = views[0];
  const shown = filter === ALL ? views : views.filter((v) => v.resource.id === filter);
  const tabs = [{ id: ALL, name: "All", short: first.resources.some((r) => r.short) }, ...first.resources];
  const period = first.days === 0 ? "so far" : `in the last ${formatDays(first.days)}`;
  const single = shown.length === 1;

  return (
    <PageTemplate
      top={
        <div className="flex flex-col gap-3">
          <div className="flex items-center gap-4">
            <PageTitle title={first.name} subtitle={first.kingdom?.name ?? "no kingdom"} />
            <TimeRangeFilter value={timeRange} onChange={setTimeRange} />
          </div>
          <ResourceTabs resources={tabs} selectedId={filter} onSelect={setFilter} />
        </div>
      }
    >
      <div className="flex flex-col gap-8 text-xs">
        {!first.trades && <WarningText>No working Trading Hall: this town neither sends nor gets goods.</WarningText>}
        {shown.map((view) => {
          const cover = coverDays(view.held, view.needADay);
          return (
            <section key={view.resource.id} className="flex flex-col gap-3">
              <div className="flex items-baseline gap-3 border-b pb-1">
                <h2 className="font-heading text-sm font-semibold tracking-[0.15em] uppercase">{view.resource.name}</h2>
                <p className="text-muted-foreground tabular-nums">
                  {formatNumber(view.held)} held · {formatNumber(view.needADay)} needed a day
                  {cover !== null && ` · ${formatDays(cover)}`}
                </p>
              </div>
              <StockBoard
                view={view}
                period={period}
                barHeight={single ? 640 : 360}
                editable
                onChangePlan={(plan) => setTownStock(view.id, view.resource.id, plan).then(() => setChanges((n) => n + 1))}
                onOpenAgreement={setRequest}
              />
            </section>
          );
        })}
      </div>
      <AgreementDialog
        request={request}
        view={agreement}
        onClose={() => setRequest(null)}
        onSave={(plan) =>
          setAgreement(plan).then(() => {
            setRequest(null);
            setChanges((n) => n + 1);
          })
        }
      />
    </PageTemplate>
  );
};

export default ResourcesContainer;
