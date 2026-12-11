import type { LandGroundView } from "@/types";
import { formatNumber } from "@/utils/format";

interface GroundListProps {
  grounds: LandGroundView[];
}

const GroundList = ({ grounds }: GroundListProps) => {

  if (grounds.length === 0) {
    return <div className="text-muted-foreground">No usable ground</div>;
  }

  return (
    <ul className="flex flex-col gap-1">
      {grounds.map((g) => (
        <li key={g.id}>
          <div className="flex items-baseline justify-between gap-2 tabular-nums">
            <span className="font-semibold">{g.name}</span>
            <span>
              {formatNumber(g.acres - g.usedAcres)} <span className="text-muted-foreground">free / {formatNumber(g.acres)} ac</span>
            </span>
          </div>
          {g.buildings.length > 0 && (
            <div className="text-[10px] text-muted-foreground">{g.buildings.map((b) => b.name).join(", ")}</div>
          )}
        </li>
      ))}
    </ul>
  );
};

export default GroundList;
