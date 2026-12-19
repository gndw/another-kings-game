import { ArrowDownIcon, ArrowUpIcon, XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { TownChoiceView } from "@/types";

interface TownPickerProps {
  label: string;
  picked: string[];
  choices: TownChoiceView[];
  blocked: string[];
  answers?: boolean[];
  answered: string | null;
  unanswered: string | null;
  editable: boolean;
  emptyText: string;
  onChange: (towns: string[]) => void;
  onEditing?: (isEditing: boolean) => void;
}

const TownPicker = ({ label, picked, choices, blocked, answers, answered, unanswered, editable, emptyText, onChange, onEditing }: TownPickerProps) => {

  const choice = (id: string) => choices.find((c) => c.id === id);
  const left = choices.filter((c) => !picked.includes(c.id) && !blocked.includes(c.id));

  const swap = (i: number, j: number) => {
    const next = [...picked];
    [next[i], next[j]] = [next[j], next[i]];
    onChange(next);
  };

  return (
    <div className="flex flex-col gap-1">
      {picked.length === 0 && <p className="text-[11px] leading-snug text-muted-foreground">{emptyText}</p>}
      {picked.length > 0 && (
        <ol className="flex flex-col">
          {picked.map((id, i) => (
            <li key={id} className="flex items-center justify-between gap-2">
              <span className="min-w-0 truncate">
                <span className="mr-2 text-muted-foreground tabular-nums">{i + 1}.</span>
                {choice(id)?.name ?? id}
                <span className="ml-2 text-muted-foreground">{choice(id)?.kingdom}</span>
                {answers?.[i] === true && answered && <span className="ml-2 text-muted-foreground">· {answered}</span>}
                {answers?.[i] === false && unanswered && <span className="ml-2 font-semibold text-warning-text">· {unanswered}</span>}
              </span>
              {editable && (
                <span className="flex shrink-0 items-center">
                  <Button variant="ghost" size="icon-xs" disabled={i === 0} title="Higher priority" aria-label={`${label}: move up`} onClick={() => swap(i, i - 1)}>
                    <ArrowUpIcon />
                  </Button>
                  <Button variant="ghost" size="icon-xs" disabled={i === picked.length - 1} title="Lower priority" aria-label={`${label}: move down`} onClick={() => swap(i, i + 1)}>
                    <ArrowDownIcon />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon-xs"
                    title="Remove town"
                    aria-label={`${label}: remove`}
                    onClick={() => onChange(picked.filter((t) => t !== id))}
                  >
                    <XIcon />
                  </Button>
                </span>
              )}
            </li>
          ))}
        </ol>
      )}
      {editable && left.length > 0 && (
        <Select value="" onValueChange={(id) => onChange([...picked, id])} onOpenChange={onEditing}>
          <SelectTrigger size="sm" className="w-56 text-xs" aria-label={label}>
            <SelectValue placeholder="Add a town…" />
          </SelectTrigger>
          <SelectContent position="popper">
            {left.map((c) => (
              <SelectItem key={c.id} value={c.id} className="text-xs">
                {c.name} · {c.kingdom}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    </div>
  );
};

export default TownPicker;
