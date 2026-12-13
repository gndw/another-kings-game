import type { HouseholdsView } from "@/types";
import { formatNumber } from "@/utils/format";

interface HouseholdSummaryProps {
  households: HouseholdsView;
}

/** How many live in a town, and how well. */
const HouseholdSummary = ({ households }: HouseholdSummaryProps) => {

  return (
    <div className="tabular-nums">
      <div className="font-semibold">
        {formatNumber(households.count)} households · {formatNumber(households.people)} people
      </div>
      <div className="text-muted-foreground">
        {formatNumber(households.employed)} working · {formatNumber(households.count - households.employed)} without a job
      </div>
      <div className="text-muted-foreground">
        {households.lifestyles.map((l) => `${formatNumber(l.count)} ${l.name.toLowerCase()}`).join(" · ")}
      </div>
    </div>
  );
};

export default HouseholdSummary;
