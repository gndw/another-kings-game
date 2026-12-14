import type { StorageShareView } from "@/types";
import { formatNumber } from "@/utils/format";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";

interface StorageSplitProps {
  /** Every resource, with the room kept for it. */
  shares: StorageShareView[];
  capacity: number;
  onSetShare: (resourceId: string, percent: number) => void;
  /** Whether the player is typing in it. */
  onEditing: (isEditing: boolean) => void;
}

/** How much the buttons change a share by, in percent. */
const STEP = 5;
/** The smallest part of the bar wide enough for its name, in percent. */
const NAMED_FROM = 15;

/**
 * How storehouses are split: a bar with a part for each good that has its own room and one for the shared room, each
 * filled as far as it is used, and below it a line for each good to set its share.
 */
const StorageSplit = ({ shares, capacity, onSetShare, onEditing }: StorageSplitProps) => {

  const own = shares.filter((s) => s.percent > 0);
  const shared = {
    id: "shared",
    name: "Shared",
    percent: 100 - own.reduce((sum, s) => sum + s.percent, 0),
    room: capacity - own.reduce((sum, s) => sum + s.room, 0),
    // What doesn't fit in the goods' own rooms.
    held: shares.reduce((sum, s) => sum + Math.max(0, s.held - s.room), 0),
  };
  const parts = [...own, shared].filter((p) => p.percent > 0);

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex h-5 overflow-hidden rounded-sm border">
        {parts.map((p) => (
          <div
            key={p.id}
            className="relative min-w-0 border-r last:border-r-0"
            style={{ width: `${p.percent}%` }}
            title={`${p.name} ${p.percent}%: ${formatNumber(p.held)} / ${formatNumber(p.room)}`}
          >
            <div className="absolute inset-y-0 left-0 bg-foreground/15" style={{ width: `${p.room > 0 ? Math.min(1, p.held / p.room) * 100 : 0}%` }} />
            <span className={`relative block truncate px-1 text-[10px] leading-[18px] ${p.id === "shared" ? "text-muted-foreground" : ""}`}>{p.percent >= NAMED_FROM && p.name}</span>
          </div>
        ))}
      </div>
      <ul className="grid grid-cols-[1fr_auto_auto] items-center gap-x-4 gap-y-1 tabular-nums">
        {shares.map((s) => (
          <li key={s.id} className="col-span-3 grid grid-cols-subgrid items-center">
            <span className="font-semibold">{s.name}</span>
            <span className="text-right text-muted-foreground">
              {s.percent > 0 ? `${formatNumber(s.held)} / ${formatNumber(s.room)}` : "in shared"}
            </span>
            <NumberStepper
              label={`Storage for ${s.name.toLowerCase()}`}
              value={s.percent}
              min={0}
              max={s.percent + shared.percent}
              step={STEP}
              unit="%"
              onChange={(percent) => onSetShare(s.id, percent)}
              onEditing={onEditing}
            />
          </li>
        ))}
        <li className="col-span-3 grid grid-cols-subgrid items-center border-t pt-1">
          <span>Shared</span>
          <span className="text-right text-muted-foreground">{formatNumber(shared.held)} / {formatNumber(shared.room)}</span>
          <span className="text-right">{shared.percent}%</span>
        </li>
      </ul>
    </div>
  );
};

export default StorageSplit;
