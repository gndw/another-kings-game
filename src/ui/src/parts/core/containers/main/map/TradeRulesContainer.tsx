import { useState } from "react";
import { useTownTrade } from "@/hooks/useTownTrade";
import { setTownRules } from "@/services/sim-service";
import { formatDays, formatNumber } from "@/utils/format";
import { coverDays, summarize } from "@/utils/rules";
import ResourceTabs from "../../../components/level-1/ResourceTabs/ResourceTabs";
import RuleList from "../../../components/level-2/RuleList/RuleList";

interface TradeRulesContainerProps {
  settlementId: string;
  onEditing: (isEditing: boolean) => void;
}

const DAYS = 30;

const TradeRulesContainer = ({ settlementId, onEditing }: TradeRulesContainerProps) => {

  const [resourceId, setResourceId] = useState<string | null>(null);
  const [changes, setChanges] = useState(0);
  const view = useTownTrade(settlementId, DAYS, changes);

  if (!view) {
    return <div className="text-muted-foreground">Loading…</div>;
  }

  const good = view.goods.find((g) => g.resource.id === resourceId) ?? view.goods[0] ?? null;
  if (!good) {
    return <div className="text-muted-foreground">No goods</div>;
  }

  const period = view.days === 0 ? "so far" : `in the last ${formatDays(view.days)}`;
  const cover = coverDays(good.held, good.needADay);

  return (
    <>
      <ResourceTabs
        resources={view.goods.map((g) => ({ id: g.resource.id, name: g.resource.name, short: g.short }))}
        selectedId={good.resource.id}
        onSelect={setResourceId}
      />
      <div className="text-muted-foreground tabular-nums">
        {formatNumber(good.held)} held · {formatNumber(good.needADay)} needed a day
        {cover !== null && ` · ${formatDays(cover)}`}
      </div>
      <RuleList
        rules={good.rules}
        links={good.links}
        summaries={good.rules.map((_, i) => summarize([good], i))}
        choices={good.choices}
        maxDays={view.maxDays}
        period={period}
        editable
        onChange={(next) => setTownRules(view.id, good.resource.id, next).then(() => setChanges((n) => n + 1))}
        onEditing={onEditing}
      />
    </>
  );
};

export default TradeRulesContainer;
