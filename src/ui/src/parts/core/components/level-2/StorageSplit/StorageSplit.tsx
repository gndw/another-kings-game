import { XIcon } from "lucide-react";
import { useRef } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { StorageShareView } from "@/types";
import { formatNumber } from "@/utils/format";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

interface StorageSplitProps {
  /** Every resource, with the room kept for it. */
  shares: StorageShareView[];
  capacity: number;
  onSetShare: (resourceId: string, percent: number) => void;
  /** Whether the player is typing in it or picking a good. */
  onEditing: (isEditing: boolean) => void;
}

/** How much the buttons change a share by, and what a good starts with, in percent. */
const STEP = 5;
/** The smallest part of the bar wide enough for its name, in percent. */
const NAMED_FROM = 15;

/**
 * How storehouses are split: a bar with a part for each good that has its own room and one for the shared room, each
 * filled as far as it is used, and below it a line to set the share of each good that has its own room. The others are
 * only offered to pick from, so the list stays short however many goods there are.
 */
const StorageSplit = ({ shares, capacity, onSetShare, onEditing }: StorageSplitProps) => {

  // The good last picked from the list: its line appears with the cursor in it, to type its share at once.
  const picked = useRef<string | null>(null);

  const own = shares.filter((s) => s.percent > 0);
  const others = shares.filter((s) => s.percent === 0);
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
          <HoverInfo key={p.id} text={`${p.name} ${p.percent}%: ${formatNumber(p.held)} / ${formatNumber(p.room)}`}>
            <div
              className="relative min-w-0 border-r last:border-r-0"
              style={{ width: `${p.percent}%` }}
            >
              <div className="absolute inset-y-0 left-0 bg-foreground/15" style={{ width: `${p.room > 0 ? Math.min(1, p.held / p.room) * 100 : 0}%` }} />
              <span className={`relative block truncate px-1 text-[10px] leading-[18px] ${p.id === "shared" ? "text-muted-foreground" : ""}`}>{p.percent >= NAMED_FROM && p.name}</span>
            </div>
          </HoverInfo>
        ))}
      </div>
      <ul className="grid grid-cols-[1fr_auto_auto_auto] items-center gap-x-4 gap-y-1 tabular-nums">
        {own.map((s) => (
          <li key={s.id} className="col-span-4 grid grid-cols-subgrid items-center">
            <span className="font-semibold">{s.name}</span>
            <span className="text-right text-muted-foreground">{formatNumber(s.held)} / {formatNumber(s.room)}</span>
            <NumberStepper
              label={`Storage for ${s.name.toLowerCase()}`}
              value={s.percent}
              min={0}
              max={s.percent + shared.percent}
              step={STEP}
              unit="%"
              autoFocus={s.id === picked.current}
              onChange={(percent) => onSetShare(s.id, percent)}
              onEditing={onEditing}
            />
            <Button variant="ghost" size="icon-xs" className="-ml-3" onClick={() => onSetShare(s.id, 0)} aria-label={`No room for ${s.name.toLowerCase()} alone`} title="Back to shared">
              <XIcon />
            </Button>
          </li>
        ))}
        <li className={`col-span-4 grid grid-cols-subgrid items-center ${own.length > 0 ? "border-t pt-1" : ""}`}>
          <span>Shared</span>
          <span className="text-right text-muted-foreground">{formatNumber(shared.held)} / {formatNumber(shared.room)}</span>
          <span className="col-span-2 text-right">{shared.percent}%</span>
        </li>
      </ul>
      {others.length > 0 && (
        // Always back to its placeholder: picking a good adds its line above.
        <Select
          value=""
          disabled={shared.percent === 0}
          onValueChange={(resourceId) => {
            picked.current = resourceId;
            onSetShare(resourceId, Math.min(STEP, shared.percent));
          }}
          onOpenChange={(isOpen) => {
            if (isOpen) picked.current = null;
            // After a pick the player goes on in the good's own line, so they are not done yet.
            if (isOpen || picked.current === null) onEditing(isOpen);
          }}
        >
          <SelectTrigger size="sm" className="w-full text-xs" aria-label="Keep room for a good">
            <SelectValue placeholder={shared.percent === 0 ? "No shared room left to give" : "Keep room for…"} />
          </SelectTrigger>
          <SelectContent position="popper" onCloseAutoFocus={(e) => picked.current !== null && e.preventDefault()}>
            {others.map((s) => (
              <SelectItem key={s.id} value={s.id} className="text-xs">{s.name}</SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    </div>
  );
};

export default StorageSplit;
