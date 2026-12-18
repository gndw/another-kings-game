import type { HouseholdsView } from "@/types";
import { formatNumber } from "@/utils/format";
import LifestyleBar from "../LifestyleBar/LifestyleBar";

interface HouseholdSummaryProps {
  households: HouseholdsView;
}

const HouseholdSummary = ({ households }: HouseholdSummaryProps) => {

  const employed = households.count > 0 ? Math.floor((households.employed / households.count) * 100) : null;

  return (
    <div className="flex flex-col gap-1 tabular-nums">
      <div className="flex justify-between gap-2">
        <span className="font-semibold">
          {formatNumber(households.count)} households · {formatNumber(households.people)} people
        </span>
        <span className="text-muted-foreground">
          {[households.happiness !== null && `${Math.round(households.happiness * 100)}% happy`, employed !== null && `${employed}% employed`].filter(Boolean).join(" · ")}
        </span>
      </div>
      <LifestyleBar lifestyles={households.lifestyles} />
    </div>
  );
};

export default HouseholdSummary;
