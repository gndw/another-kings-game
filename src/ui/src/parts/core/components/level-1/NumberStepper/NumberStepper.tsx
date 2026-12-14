import { MinusIcon, PlusIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Input } from "@/parts/core/components/ui/input";

interface NumberStepperProps {
  /** What it sets, for screen readers. */
  label: string;
  value: number;
  min: number;
  max: number;
  /** How much the buttons add or take; 1 if left out. */
  step?: number;
  /** Shown after the number, such as "%". */
  unit?: string;
  /** Start with the cursor in it, when it appears. */
  autoFocus?: boolean;
  /** Called with a whole number from `min` to `max`. */
  onChange: (value: number) => void;
  /** Called with true when the player starts typing in it and false when they are done. */
  onEditing?: (isEditing: boolean) => void;
}

/** A whole number to type in or to step up and down. What is typed counts on Enter or on leaving the field; Escape drops it. */
const NumberStepper = ({ label, value, min, max, step = 1, unit, autoFocus, onChange, onEditing }: NumberStepperProps) => {

  const [text, setText] = useState(String(value));

  useEffect(() => setText(String(value)), [value]);

  const choose = (next: number) => {
    const chosen = Math.min(max, Math.max(min, next));
    setText(String(chosen));
    if (chosen !== value) onChange(chosen);
  };

  // An empty field goes back to what it was.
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
