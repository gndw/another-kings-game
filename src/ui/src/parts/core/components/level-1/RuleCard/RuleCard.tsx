import { ArrowDownIcon, ArrowUpIcon, XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import type { RuleChoicesView, RuleView } from "@/types";
import { formatNumber } from "@/utils/format";
import { ruleDescription, ruleTitle, townLists, type RuleSummary } from "@/utils/rules";
import NumberStepper from "../NumberStepper/NumberStepper";
import HoverInfo from "../HoverInfo/HoverInfo";
import TownPicker from "../TownPicker/TownPicker";
import WarningText from "../WarningText/WarningText";

interface RuleCardProps {
  position: number;
  rule: RuleView;
  rules: RuleView[];
  links?: boolean[][];
  summary: RuleSummary | null;
  choices: RuleChoicesView;
  maxDays: number;
  period: string;
  editable: boolean;
  isFirst: boolean;
  isLast: boolean;
  onChange: (rule: RuleView) => void;
  onMoveUp: () => void;
  onMoveDown: () => void;
  onRemove: () => void;
  onEditing?: (isEditing: boolean) => void;
}

const describe = (rule: RuleView, s: RuleSummary, period: string): string[] => {
  const money = s.money ? ` · ${formatNumber(Math.round(s.money.amount))} ${s.money.name.toLowerCase()}` : "";
  if (rule.kind === "reserve") {
    return [
      `Holds ${formatNumber(s.met)} of ${formatNumber(s.wanted)}`,
      `${formatNumber(s.incoming)} on the way · ${formatNumber(s.ordered)} ordered today`,
      `Brought in ${formatNumber(s.moved)} ${period}${money}`,
    ];
  }
  return [
    `Gave ${formatNumber(s.moved)} ${period}${money}`,
    `Gives ${formatNumber(s.met)} today${rule.kind === "export" ? "" : ` of ${formatNumber(s.wanted)} asked for`}`,
  ];
};

const RuleCard = ({ position, rule, rules, links, summary, choices, maxDays, period, editable, isFirst, isLast, onChange, onMoveUp, onMoveDown, onRemove, onEditing }: RuleCardProps) => {

  return (
    <div className={`flex flex-col gap-1.5 rounded-sm border p-2 ${editable ? "" : "opacity-60"}`}>
      <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
        <h4 className="font-semibold">
          <span className="mr-2 text-muted-foreground tabular-nums">{position}</span>
          {ruleTitle(rule)}
        </h4>
        {editable && (
          <div className="flex items-center gap-1">
            {rule.kind === "reserve" && (
              <NumberStepper label="Reserve days" value={rule.days} min={1} max={maxDays} unit="days" onChange={(days) => onChange({ ...rule, days })} onEditing={onEditing} />
            )}
            <Button variant="ghost" size="icon-xs" disabled={isFirst} title="Move up" aria-label="Move up" onClick={onMoveUp}>
              <ArrowUpIcon />
            </Button>
            <Button variant="ghost" size="icon-xs" disabled={isLast} title="Move down" aria-label="Move down" onClick={onMoveDown}>
              <ArrowDownIcon />
            </Button>
            <Button variant="ghost" size="icon-xs" title="Remove" aria-label="Remove" onClick={onRemove}>
              <XIcon />
            </Button>
          </div>
        )}
      </div>
      <p className="text-[11px] leading-snug text-muted-foreground">{ruleDescription(rule)}</p>
      {townLists(rule, rules, choices).map((list, k) => (
        <div key={list.label} className="flex flex-col gap-1">
          <h5 className="text-[11px] text-muted-foreground">{list.label}, top first</h5>
          <TownPicker
            label={list.label}
            picked={list.picked}
            choices={list.choices}
            blocked={list.blocked}
            answers={links?.[k]?.length === list.picked.length ? links[k] : undefined}
            answered={list.answered}
            unanswered={list.unanswered}
            editable={editable}
            emptyText={list.empty}
            onChange={(towns) => onChange(list.change(towns))}
            onEditing={onEditing}
          />
        </div>
      ))}
      {summary && (
        <div className="flex flex-col gap-0.5 tabular-nums">
          {describe(rule, summary, period).map((line) => (
            <p key={line}>{line}</p>
          ))}
          <HoverInfo text={[...summary.problems, ...summary.notes].join("\n") || null}>
            <div className="min-w-0">
              {summary.problems.length > 0 ? (
                <WarningText oneLine>{summary.problems.join("; ")}</WarningText>
              ) : (
                <p className="truncate text-muted-foreground first-letter:uppercase">{summary.notes.join("; ") || "No problems"}</p>
              )}
            </div>
          </HoverInfo>
        </div>
      )}
    </div>
  );
};

export default RuleCard;
