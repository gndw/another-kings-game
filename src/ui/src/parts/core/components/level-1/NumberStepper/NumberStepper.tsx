import { MinusIcon, PlusIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";

interface NumberStepperProps {
  value: number;
  min: number;
  max: number;
  /** What is being counted, for screen readers. */
  label: string;
  onChange: (value: number) => void;
}

/** A whole number with a button on each side to lower and raise it. */
const NumberStepper = ({ value, min, max, label, onChange }: NumberStepperProps) => {

  return (
    <div className="flex items-center gap-1" role="group" aria-label={label}>
      <Button variant="outline" size="icon-xs" disabled={value <= min} onClick={() => onChange(value - 1)} aria-label="Fewer">
        <MinusIcon />
      </Button>
      <span className="w-6 text-center font-semibold tabular-nums" aria-live="polite">{value}</span>
      <Button variant="outline" size="icon-xs" disabled={value >= max} onClick={() => onChange(value + 1)} aria-label="More">
        <PlusIcon />
      </Button>
    </div>
  );
};

export default NumberStepper;
