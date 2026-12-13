import type { HouseholdsView } from "@/types";
import { formatNumber } from "@/utils/format";
import LifestyleBar from "../LifestyleBar/LifestyleBar";

interface HouseholdSummaryProps {
  households: HouseholdsView;
}

/** How many live in a town, how many of its households have a job, and how well they live. */
const HouseholdSummary = ({ households }: HouseholdSummaryProps) => {

  // Rounded down, so that 100% means everyone.
  const employed = households.count > 0 ? Math.floor((households.employed / households.count) * 100) : null;

  return (
    <div className="flex flex-col gap-1 tabular-nums">
      <div className="flex justify-between gap-2">
        <span className="font-semibold">
          {formatNumber(households.count)} households · {formatNumber(households.people)} people
        </span>
        {employed !== null && <span className="text-muted-foreground">{employed}% employed</span>}
      </div>
      <LifestyleBar lifestyles={households.lifestyles} />
    </div>
  );
};

export default HouseholdSummary;
