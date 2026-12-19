import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { RuleChoicesView, RuleKind, RuleView } from "@/types";
import { newRule, RULE_KINDS, type RuleSummary } from "@/utils/rules";
import RuleCard from "../../level-1/RuleCard/RuleCard";

interface RuleListProps {
  rules: RuleView[];
  links?: boolean[][][];
  summaries: (RuleSummary | null)[];
  choices: RuleChoicesView;
  maxDays: number;
  period: string;
  editable: boolean;
  onChange: (rules: RuleView[]) => void;
  onEditing?: (isEditing: boolean) => void;
}

const RuleList = ({ rules, links, summaries, choices, maxDays, period, editable, onChange, onEditing }: RuleListProps) => {

  const swap = (i: number, j: number) => {
    const next = [...rules];
    [next[i], next[j]] = [next[j], next[i]];
    onChange(next);
  };

  const add = (kind: RuleKind) => {
    const rule = newRule(kind, choices);
    if (rule) onChange([...rules, rule]);
  };

  return (
    <div className="flex flex-col gap-2">
      {rules.length === 0 && <p className="text-[11px] leading-snug text-muted-foreground">No rules: the town keeps what it has and asks for nothing.</p>}
      {rules.map((rule, i) => (
        <RuleCard
          key={`${i}-${rule.kind}`}
          position={i + 1}
          rule={rule}
          rules={rules}
          links={links?.[i]}
          summary={summaries[i] ?? null}
          choices={choices}
          maxDays={maxDays}
          period={period}
          editable={editable}
          isFirst={i === 0}
          isLast={i === rules.length - 1}
          onChange={(changed) => onChange(rules.map((r, k) => (k === i ? changed : r)))}
          onMoveUp={() => swap(i, i - 1)}
          onMoveDown={() => swap(i, i + 1)}
          onRemove={() => onChange(rules.filter((_, k) => k !== i))}
          onEditing={onEditing}
        />
      ))}
      <p className="text-[11px] leading-snug text-muted-foreground">What is left after the last rule stays in store, and rots if there is no room for it.</p>
      {editable && (
        <Select value="" onValueChange={(kind) => add(kind as RuleKind)} onOpenChange={onEditing}>
          <SelectTrigger size="sm" className="w-56 text-xs" aria-label="Add a rule">
            <SelectValue placeholder="Add a rule…" />
          </SelectTrigger>
          <SelectContent position="popper">
            {RULE_KINDS.map((k) => (
              <SelectItem key={k.kind} value={k.kind} className="text-xs">{k.label}</SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    </div>
  );
};

export default RuleList;
