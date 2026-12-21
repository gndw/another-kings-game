import { useState } from "react";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { useTrade } from "@/hooks/useTrade";
import { setPact } from "@/services/sim-service";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import { formatDays, formatNumber } from "@/utils/format";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import Section from "../../../components/level-1/Section/Section";
import TimeRangeFilter from "../../../components/level-1/TimeRangeFilter/TimeRangeFilter";
import FlowTable from "../../../components/level-2/FlowTable/FlowTable";
import PactTable from "../../../components/level-2/PactTable/PactTable";
import RouteTable from "../../../components/level-2/RouteTable/RouteTable";
import LoadStatusContainer from "../../LoadStatusContainer";

const TradeContainer = () => {

  const [kingdomId, setKingdomId] = useState("");
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const [changes, setChanges] = useState(0);
  const trade = useTrade(kingdomId, timeRange.days, changes);

  if (!trade) {
    return <LoadStatusContainer what="trade" error={null} />;
  }

  const carts = trade.routes.reduce((n, r) => n + r.deal.carts.from + r.deal.carts.to, 0);
  const period = trade.days === 0 ? "so far" : `last ${formatDays(trade.days)}`;

  return (
    <PageTemplate
      top={
        <div className="flex items-center gap-4">
          <PageTitle title="Trade" subtitle={`${trade.kingdom.name} · ${formatNumber(carts)} carts on its trade routes`} />
          <Select value={trade.kingdom.id} onValueChange={setKingdomId}>
            <SelectTrigger size="sm" className="w-52 text-xs" aria-label="Kingdom">
              <SelectValue />
            </SelectTrigger>
            <SelectContent position="popper">
              {trade.kingdoms.map((k) => (
                <SelectItem key={k.id} value={k.id} className="text-xs">{k.name}</SelectItem>
              ))}
            </SelectContent>
          </Select>
          <TimeRangeFilter value={timeRange} onChange={setTimeRange} />
        </div>
      }
    >
      <div className="flex flex-col gap-6">
        <Section title="Pacts" aside={`${period} · towns of kingdoms with a pact buy each other's surplus at its full price`}>
          <PactTable partners={trade.partners} onSetPact={(id, on) => setPact(trade.kingdom.id, id, on).then(() => setChanges((n) => n + 1))} />
        </Section>
        <Section title="Goods moved" aside={period}>
          <FlowTable flows={trade.flows} />
        </Section>
        <Section title="Trade routes" aside="carts are added and retired as the amounts change">
          <RouteTable routes={trade.routes} />
        </Section>
      </div>
    </PageTemplate>
  );
};

export default TradeContainer;
