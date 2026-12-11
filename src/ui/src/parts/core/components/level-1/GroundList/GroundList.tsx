import type { LandGroundView } from "@/types";
import { formatNumber } from "@/utils/format";

interface GroundListProps {
  grounds: LandGroundView[];
}

const GroundList = ({ grounds }: GroundListProps) => {

  if (grounds.length === 0) {
    return <div className="text-sm text-muted-foreground">No usable ground</div>;
  }

  return (
    <ul className="flex flex-col gap-2">
      {grounds.map((g) => (
        <li key={g.id}>
          <div className="flex items-baseline justify-between gap-3">
            <span className="font-semibold">{g.name}</span>
            <span className="text-xs tabular-nums">
              {formatNumber(g.acres - g.usedAcres)} free / {formatNumber(g.acres)} acres
            </span>
          </div>
          {g.buildings.length > 0 && (
            <div className="text-xs text-muted-foreground">
              {g.buildings.map((b) => `${b.name} (${b.produces.map((r) => r.name).join(", ")})`).join(", ")}
            </div>
          )}
        </li>
      ))}
    </ul>
  );
};

export default GroundList;
