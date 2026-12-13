import type { HouseholdsView } from "@/types";
import { formatNumber } from "@/utils/format";

interface HouseholdCardProps {
  households: HouseholdsView;
}

/** A settlement's households: how many of each class, how well they lived today, their jobs and goods. */
const HouseholdCard = ({ households }: HouseholdCardProps) => {

  const fed = Math.round(households.fed * 100);
  const jobless = households.count - households.employed;
  const owned = households.goods.map((g) => `${formatNumber(g.amount)} ${g.name}`).join(", ") || "nothing";

  return (
    <div className="flex flex-col gap-0.5 tabular-nums">
      <div className="flex items-baseline justify-between gap-2">
        <span className="font-semibold">
          {households.classes.map((c) => `${formatNumber(c.count)} ${c.name} household${c.count === 1 ? "" : "s"}`).join(", ") || "Nobody"}
        </span>
        <span className={`text-[10px] tracking-wider uppercase ${households.hungry > 0 ? "text-foreground" : "text-muted-foreground"}`}>
          Fed {fed}%
        </span>
      </div>
      <div className="text-muted-foreground">
        {formatNumber(households.people)} people · {formatNumber(households.employed)} working
        {jobless > 0 && ` · ${formatNumber(jobless)} without a job`}
      </div>
      {households.hungry > 0 && <div>{formatNumber(households.hungry)} hungry households</div>}
      <div className="text-muted-foreground">Own {owned}</div>
    </div>
  );
};

export default HouseholdCard;
