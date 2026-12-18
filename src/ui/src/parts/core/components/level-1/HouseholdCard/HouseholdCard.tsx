import type { HouseholdsView } from "@/types";
import { formatCoins, formatNumber } from "@/utils/format";

interface HouseholdCardProps {
  households: HouseholdsView;
}

const HouseholdCard = ({ households }: HouseholdCardProps) => {

  const jobless = households.count - households.employed;
  const lifestyles = households.lifestyles.map((l) => `${formatNumber(l.count)} ${l.name.toLowerCase()}`).join(" · ");
  const owned = households.goods.map((g) => `${formatNumber(g.amount)} ${g.name}`).join(", ") || "nothing";

  return (
    <div className="flex flex-col gap-0.5 tabular-nums">
      <div className="font-semibold">
        {households.classes.map((c) => `${formatNumber(c.count)} ${c.name} household${c.count === 1 ? "" : "s"}`).join(", ") || "Nobody"}
      </div>
      <div className="text-muted-foreground">
        {formatNumber(households.people)} people · {formatNumber(households.employed)} working
        {jobless > 0 && ` · ${formatNumber(jobless)} without a job`}
      </div>
      {households.happiness !== null && <div className="text-muted-foreground">Happiness: {Math.round(households.happiness * 100)}%</div>}
      {lifestyles && <div className="text-muted-foreground">Living: {lifestyles}</div>}
      <div className="text-muted-foreground">Own {owned}</div>
      <div className="text-muted-foreground">Coins: {formatCoins(households.coins)}</div>
    </div>
  );
};

export default HouseholdCard;
