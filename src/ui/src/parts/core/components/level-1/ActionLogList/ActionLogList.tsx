import type { ActionLogEntryView, ResourceAmountView } from "@/types";
import { formatDate, formatNumber } from "@/utils/format";

interface ActionLogListProps {
  /** Newest first. */
  entries: ActionLogEntryView[];
}

const amounts = (list: ResourceAmountView[]) => list.map((a) => `${formatNumber(a.amount)} ${a.name}`).join(", ");

/** One entry as a sentence. Deliveries are the town administration's doing; shipments between
 * towns are the kingdom steward's. */
const describe = (e: ActionLogEntryView): string => {
  const goods = amounts(e.goods);
  switch (e.kind) {
    case "consumed":
      return `${e.building} consumed ${goods}`;
    case "produced":
      return `${e.building} produced ${goods}`;
    case "eaten":
      return `People ate ${goods}`;
    case "delivered":
      return `Administration delivered ${goods} from ${e.building} to ${e.to ?? "?"}`;
    case "shipped":
      return `Steward shipped ${goods} to ${e.otherSettlement ?? "?"}`;
    case "received":
      return `Steward brought ${goods} from ${e.otherSettlement ?? "?"}`;
  }
};

const ActionLogList = ({ entries }: ActionLogListProps) => {

  if (entries.length === 0) {
    return <div className="text-muted-foreground">Nothing has happened yet</div>;
  }

  // Entries come newest first; group the runs that share a date.
  const days: { key: string; label: string; entries: ActionLogEntryView[] }[] = [];
  for (const e of entries) {
    const key = `${e.year}-${e.month}-${e.day}`;
    const last = days[days.length - 1];
    if (last && last.key === key) {
      last.entries.push(e);
    } else {
      days.push({ key, label: formatDate(e.year, e.monthName, e.day), entries: [e] });
    }
  }

  return (
    <div className="flex flex-col gap-2">
      {days.map((day) => (
        <div key={day.key}>
          <div className="mb-0.5 text-[10px] font-semibold tracking-wider uppercase">{day.label}</div>
          <ul className="flex flex-col gap-0.5 text-[10px] text-muted-foreground tabular-nums">
            {day.entries.map((e, i) => (
              <li key={i}>{describe(e)}</li>
            ))}
          </ul>
        </div>
      ))}
    </div>
  );
};

export default ActionLogList;
