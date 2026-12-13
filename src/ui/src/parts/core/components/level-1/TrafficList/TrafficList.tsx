import type { Traffic } from "@/utils/convoys";
import { formatNumber } from "@/utils/format";

interface TrafficListProps {
  traffic: Traffic[];
}

const arrival = (days: number) => (days === 0 ? "waiting to unload" : days === 1 ? "tomorrow" : `in ${formatNumber(days)} days`);

/** Goods on the road to a town (←) and away from it (→), with when the first of them arrive. */
const TrafficList = ({ traffic }: TrafficListProps) => {

  if (traffic.length === 0) {
    return <div className="text-muted-foreground">Nothing on the road</div>;
  }

  return (
    <ul className="flex flex-col gap-0.5 tabular-nums">
      {traffic.map((t) => (
        <li key={t.key} className="flex items-baseline justify-between gap-3">
          <span>
            <span className="text-muted-foreground">{t.isArriving ? "←" : "→"}</span> <span className="font-semibold">{t.town}</span>{" "}
            {formatNumber(t.amount)} {t.good.toLowerCase()}
            {t.isExport && <span className="text-muted-foreground"> for overseas</span>}
          </span>
          <span className="text-right whitespace-nowrap text-muted-foreground">{arrival(t.days)}</span>
        </li>
      ))}
    </ul>
  );
};

export default TrafficList;
