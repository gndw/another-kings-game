import { PauseIcon, PlayIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import type { ClockView } from "@/types";
import { formatDate } from "@/utils/format";

interface TimeControlsProps {
  clock: ClockView;
  onSelectSpeed: (speed: number) => void;
  onTogglePause: () => void;
}

const TimeControls = ({ clock, onSelectSpeed, onTogglePause }: TimeControlsProps) => {

  // Three columns: an empty one, the date, and the controls; the outer two share the spare width
  // equally, so the date sits in the middle of the bar whatever the controls' width.
  return (
    <div className="grid w-full grid-cols-[1fr_auto_1fr] items-center gap-3">
      <div />
      <div className={`text-sm font-semibold tabular-nums ${clock.paused ? "text-muted-foreground" : ""}`}>
        {formatDate(clock.year, clock.monthName, clock.day)}
      </div>
      <div className="flex items-center justify-end gap-3">
        {clock.paused && <span className="text-[11px] tracking-[0.2em] text-muted-foreground uppercase">Paused</span>}
        <Button
          variant={clock.paused ? "outline" : "ghost"}
          size="icon-sm"
          onClick={onTogglePause}
          aria-label={clock.paused ? "Resume (Space)" : "Pause (Space)"}
          title={clock.paused ? "Resume (Space)" : "Pause (Space)"}
        >
          {clock.paused ? <PlayIcon /> : <PauseIcon />}
        </Button>
        <div className="flex items-center gap-1">
          {clock.speeds.map((speed, i) => (
            <Button
              key={speed}
              variant={speed === clock.speed ? "default" : "ghost"}
              size="xs"
              className="min-w-7 tabular-nums"
              onClick={() => onSelectSpeed(speed)}
              title={`${speed} ${speed === 1 ? "day" : "days"} a second (${i + 1})`}
            >
              {speed}
            </Button>
          ))}
        </div>
      </div>
    </div>
  );
};

export default TimeControls;
