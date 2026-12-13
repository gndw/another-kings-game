import type { LandGroundView } from "@/types";
import { formatNumber } from "@/utils/format";

interface GroundSummaryProps {
  grounds: LandGroundView[];
}

/** How much of each ground is still free to build on. */
const GroundSummary = ({ grounds }: GroundSummaryProps) => {

  if (grounds.length === 0) {
    return <div className="text-muted-foreground">No usable ground</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {grounds.map((g) => (
        <li key={g.id} className="flex items-baseline justify-between gap-3">
          <span className="font-semibold">{g.name}</span>
          <span>
            {formatNumber(g.acres - g.usedAcres)} <span className="text-muted-foreground">of {formatNumber(g.acres)} acres free</span>
          </span>
        </li>
      ))}
    </ul>
  );
};

export default GroundSummary;
