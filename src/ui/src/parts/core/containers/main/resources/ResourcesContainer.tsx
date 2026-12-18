import { useState } from "react";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { useResourceRules } from "@/hooks/useResourceRules";
import { setRules, setTownRules } from "@/services/sim-service";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { RuleView } from "@/types";
import { formatDays } from "@/utils/format";
import { summarize } from "@/utils/rules";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import ResourceList from "../../../components/level-1/ResourceList/ResourceList";
import Section from "../../../components/level-1/Section/Section";
import TimeRangeFilter from "../../../components/level-1/TimeRangeFilter/TimeRangeFilter";
import RuleList from "../../../components/level-2/RuleList/RuleList";
import TownStockTable from "../../../components/level-2/TownStockTable/TownStockTable";
import LoadStatusContainer from "../../LoadStatusContainer";

const ResourcesContainer = () => {

  const [kingdomId, setKingdomId] = useState("");
  const [resourceId, setResourceId] = useState("");
  const [scope, setScope] = useState<string | null>(null);
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const [changes, setChanges] = useState(0);
  const view = useResourceRules(kingdomId, resourceId, timeRange.days, changes);

  if (!view) {
    return <LoadStatusContainer what="resources" error={null} />;
  }

  const reloadAfter = (change: Promise<unknown>) => {
    change.then(() => setChanges((n) => n + 1));
  };

  const town = view.towns.find((t) => t.id === scope) ?? null;
  const rules = town ? town.rules : view.rules;
  const summaries = rules.map((_, i) => summarize(town ? [town] : view.towns.filter((t) => !t.overridden), i));
  const editable = !town || town.overridden;
  const period = view.days === 0 ? "so far" : `in the last ${formatDays(view.days)}`;
  const change = (next: RuleView[]) =>
    reloadAfter(town ? setTownRules(town.id, view.resource.id, next) : setRules(view.kingdom.id, view.resource.id, next));

  return (
    <PageTemplate
      top={
        <div className="flex items-center gap-4">
          <PageTitle title="Resources" subtitle={`${view.resource.name} · ${view.kingdom.name}`} />
          <Select
            value={view.kingdom.id}
            onValueChange={(id) => {
              setKingdomId(id);
              setScope(null);
            }}
          >
            <SelectTrigger size="sm" className="w-52 text-xs" aria-label="Kingdom">
              <SelectValue />
            </SelectTrigger>
            <SelectContent position="popper">
              {view.kingdoms.map((k) => (
                <SelectItem key={k.id} value={k.id} className="text-xs">{k.name}</SelectItem>
              ))}
            </SelectContent>
          </Select>
          <TimeRangeFilter value={timeRange} onChange={setTimeRange} />
        </div>
      }
    >
      <div className="flex gap-6 text-xs">
        <ResourceList resources={view.resources} selectedId={view.resource.id} onSelect={setResourceId} />
        <div className="flex min-w-0 flex-1 flex-col gap-6">
          <Section title="Production" aside={period}>
            <TownStockTable towns={view.towns} />
          </Section>
          <Section title="Rules" aside="each takes from what the rules above it left">
            <div className="mb-2 flex flex-wrap gap-1">
              <Button variant={town ? "ghost" : "secondary"} size="xs" className="text-xs" aria-pressed={!town} onClick={() => setScope(null)}>
                Kingdom
              </Button>
              {view.towns.map((t) => (
                <Button key={t.id} variant={t.id === scope ? "secondary" : "ghost"} size="xs" className="text-xs" aria-pressed={t.id === scope} onClick={() => setScope(t.id)}>
                  {t.name}
                  {t.overridden ? " *" : ""}
                </Button>
              ))}
            </div>
            {town && (
              <div className="mb-2 flex items-center gap-3">
                <p className="text-muted-foreground">{town.overridden ? `${town.name} follows its own rules.` : `${town.name} follows the kingdom's rules.`}</p>
                <Button
                  variant="outline"
                  size="xs"
                  className="text-xs"
                  onClick={() => reloadAfter(setTownRules(town.id, view.resource.id, town.overridden ? null : view.rules))}
                >
                  {town.overridden ? "Use the kingdom's rules" : "Give it its own rules"}
                </Button>
              </div>
            )}
            <RuleList rules={rules} summaries={summaries} towns={view.supplyTargets} maxDays={view.maxDays} period={period} editable={editable} onChange={change} />
          </Section>
        </div>
      </div>
    </PageTemplate>
  );
};

export default ResourcesContainer;
