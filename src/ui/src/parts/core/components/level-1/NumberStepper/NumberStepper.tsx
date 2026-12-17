import { MinusIcon, PlusIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Input } from "@/parts/core/components/ui/input";

interface NumberStepperProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  autoFocus?: boolean;
  onChange: (value: number) => void;
  onEditing?: (isEditing: boolean) => void;
}

const NumberStepper = ({ label, value, min, max, step = 1, unit, autoFocus, onChange, onEditing }: NumberStepperProps) => {

  const [text, setText] = useState(String(value));

  useEffect(() => setText(String(value)), [value]);

  const choose = (next: number) => {
    const chosen = Math.min(max, Math.max(min, next));
    setText(String(chosen));
    if (chosen !== value) onChange(chosen);
  };

  const typed = text === "" ? value : Number(text);

  return (
    <div className="flex items-center gap-1">
      <Button variant="outline" size="icon-xs" disabled={typed <= min} onClick={() => choose(typed - step)} aria-label={`${label}: less`}>
        <MinusIcon />
      </Button>
      <Input
        className="h-6 w-12 rounded-sm px-1 text-center text-xs tabular-nums md:text-xs"
        inputMode="numeric"
        autoFocus={autoFocus}
        aria-label={label}
        value={text}
        onChange={(e) => setText(e.target.value.replace(/\D/g, ""))}
        onFocus={(e) => {
          e.target.select();
          onEditing?.(true);
        }}
        onBlur={() => {
          choose(typed);
          onEditing?.(false);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") e.currentTarget.blur();
          if (e.key === "Escape") setText(String(value));
        }}
      />
      {unit && <span className="text-muted-foreground">{unit}</span>}
      <Button variant="outline" size="icon-xs" disabled={typed >= max} onClick={() => choose(typed + step)} aria-label={`${label}: more`}>
        <PlusIcon />
      </Button>
    </div>
  );
};

export default NumberStepper;
