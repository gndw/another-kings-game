import { TriangleAlertIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import type { ResourceSummaryView } from "@/types";
import { formatNumber } from "@/utils/format";
import { coverDays } from "@/utils/rules";

interface ResourceListProps {
  resources: ResourceSummaryView[];
  selectedId: string;
  onSelect: (resourceId: string) => void;
}

const ResourceList = ({ resources, selectedId, onSelect }: ResourceListProps) => {

  return (
    <nav className="flex w-44 shrink-0 flex-col gap-0.5" aria-label="Resources">
      {resources.map((r) => {
        const days = coverDays(r.held, r.needADay);
        const selected = r.id === selectedId;
        return (
          <Button
            key={r.id}
            variant={selected ? "secondary" : "ghost"}
            size="sm"
            className={`justify-between text-xs ${selected ? "font-semibold" : "font-normal"}`}
            aria-pressed={selected}
            onClick={() => onSelect(r.id)}
          >
            <span className="flex items-center gap-1.5">
              {r.short && <TriangleAlertIcon className="size-3 fill-warning text-warning-text" aria-label="short" />}
              {r.name}
            </span>
            <span className="text-muted-foreground tabular-nums">{days === null ? "–" : `${formatNumber(days)}d`}</span>
          </Button>
        );
      })}
    </nav>
  );
};

export default ResourceList;
