import type { BuildingView } from "@/types";
import { formatNumber } from "@/utils/format";

interface BuildingListProps {
  buildings: BuildingView[];
}

const BuildingList = ({ buildings }: BuildingListProps) => {

  if (buildings.length === 0) {
    return <div className="text-sm text-muted-foreground">Nothing built</div>;
  }

  return (
    <ul className="flex flex-col gap-2">
      {buildings.map((b) => (
        <li key={b.kind.id}>
          <div className="flex items-baseline justify-between gap-3">
            <span className="font-semibold">{b.kind.name}</span>
            <span className="text-xs text-muted-foreground">{b.levelName} / {b.kind.maxLevel}</span>
          </div>
          <div className="text-xs text-muted-foreground tabular-nums">
            {formatNumber(b.output)} {b.kind.produces.name} a month · {formatNumber(b.acres)} acres
          </div>
        </li>
      ))}
    </ul>
  );
};

export default BuildingList;
