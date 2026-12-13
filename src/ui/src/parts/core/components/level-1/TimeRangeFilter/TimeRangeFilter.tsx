import { Button } from "@/parts/core/components/ui/button";
import { TIME_RANGES, type TimeRange } from "@/constants/timeRanges";

interface TimeRangeFilterProps {
  value: TimeRange;
  onChange: (range: TimeRange) => void;
}

/** A small row of buttons to pick the time range stats are shown over. */
const TimeRangeFilter = ({ value, onChange }: TimeRangeFilterProps) => {

  return (
    <div role="group" aria-label="Time range" className="flex gap-0.5">
      {TIME_RANGES.map((range) => (
        <Button
          key={range.id}
          variant={range.id === value.id ? "secondary" : "ghost"}
          size="xs"
          className={`h-5 px-1.5 text-[10px] uppercase ${range.id === value.id ? "font-semibold" : "font-normal text-muted-foreground"}`}
          aria-pressed={range.id === value.id}
          title={range.label}
          onClick={() => onChange(range)}
        >
          {range.id}
        </Button>
      ))}
    </div>
  );
};

export default TimeRangeFilter;
