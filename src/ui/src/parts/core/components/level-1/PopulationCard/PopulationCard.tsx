import type { SettlementRowView } from "@/types";
import { formatNumber } from "@/utils/format";

interface PopulationCardProps {
  settlement: SettlementRowView;
}

/** A settlement's people: how many of each class, how well they ate today, and how many work. */
const PopulationCard = ({ settlement }: PopulationCardProps) => {

  const fed = Math.round(settlement.fed * 100);

  return (
    <div className="flex flex-col gap-0.5 tabular-nums">
      <div className="flex items-baseline justify-between gap-2">
        <span className="font-semibold">
          {settlement.population.map((p) => `${formatNumber(p.count)} ${p.name}${p.count === 1 ? "" : "s"}`).join(", ") || "Nobody"}
        </span>
        <span className={`text-[10px] tracking-wider uppercase ${fed < 100 ? "text-foreground" : "text-muted-foreground"}`}>
          Fed {fed}%
        </span>
      </div>
      <div className="text-muted-foreground">
        Working {formatNumber(settlement.employed)} of {formatNumber(settlement.workforce)} who can
      </div>
    </div>
  );
};

export default PopulationCard;
