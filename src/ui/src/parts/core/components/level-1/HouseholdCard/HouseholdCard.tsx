import type { HouseholdsView } from "@/types";
import { formatCoins, formatNumber } from "@/utils/format";

interface HouseholdCardProps {
  households: HouseholdsView;
}

/** A settlement's households: how many of each class, how they live, their jobs and goods. */
const HouseholdCard = ({ households }: HouseholdCardProps) => {

  const fed = Math.round(households.fed * 100);
  const jobless = households.count - households.employed;
  const lifestyles = households.lifestyles.map((l) => `${formatNumber(l.count)} ${l.name.toLowerCase()}`).join(" · ");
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
      {lifestyles && <div className="text-muted-foreground">Living: {lifestyles}</div>}
      {households.hungry > 0 && <div>{formatNumber(households.hungry)} hungry households</div>}
      <div className="text-muted-foreground">Own {owned}</div>
      <div className="text-muted-foreground">Coins: {formatCoins(households.coins)}</div>
    </div>
  );
};

export default HouseholdCard;
