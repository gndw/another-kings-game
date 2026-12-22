import type { ActionLogEntryView } from "@/types";
import { formatCoins, formatDate, formatNumber } from "@/utils/format";
import { householdsText, reasonText } from "@/utils/migration";

interface ActionLogListProps {
  entries: ActionLogEntryView[];
}

const describe = (e: ActionLogEntryView): { tag: string; subject: string } => {
  switch (e.kind) {
    case "consumed":
      return { tag: "Used", subject: e.building };
    case "produced":
      return { tag: "Made", subject: e.building };
    case "rotted":
      return { tag: "Lost", subject: e.building };
    case "paid":
      return { tag: "Paid", subject: `${e.building} wages` };
    case "retailed":
      return { tag: "Sold", subject: "to households" };
    case "exported":
      return { tag: "Sent", subject: `by wagon to ${e.town ?? "another town"}` };
    case "imported":
      return { tag: "Got", subject: `by wagon from ${e.town ?? "another town"}` };
    case "shipped":
      return { tag: "Shipped", subject: "to merchants overseas" };
    case "left":
      return { tag: "Left", subject: `${e.moved ? householdsText(e.moved.households, e.moved.people, e.moved.class) : "Households"} for ${e.town ?? "another town"}${e.moved ? `, ${reasonText(e.moved.reason)}` : ""}` };
    case "arrived":
      return { tag: "Came", subject: `${e.moved ? householdsText(e.moved.households, e.moved.people, e.moved.class) : "Households"} from ${e.town ?? "another town"}${e.moved ? `, ${reasonText(e.moved.reason)}` : ""}` };
  }
};

const ActionLogList = ({ entries }: ActionLogListProps) => {

  if (entries.length === 0) {
    return <div className="text-muted-foreground">Nothing has happened yet</div>;
  }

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
        <section key={day.key}>
          <h4 className="sticky top-0 bg-card py-0.5 text-[10px] font-semibold tracking-wider uppercase">{day.label}</h4>
          <ul className="grid grid-cols-[4.5rem_1fr_auto] gap-x-2 gap-y-0.5 text-[11px] tabular-nums">
            {day.entries.map((e, i) => {
              const { tag, subject } = describe(e);
              return (
                <li key={i} className="col-span-3 grid grid-cols-subgrid text-muted-foreground">
                  <span className="col-start-1 row-start-1 text-[10px] tracking-wider uppercase">{tag}</span>
                  <span className="col-start-2 row-start-1 truncate" title={subject}>{subject}</span>
                  <span className="col-start-3 row-start-1 text-right">
                    {e.goods.map((g) => (
                      <span key={g.id} className="block">
                        {formatNumber(g.amount)} {g.name}
                      </span>
                    ))}
                  </span>
                  {e.money !== null && (
                    <span className={`col-span-2 col-start-2 text-right ${e.goods.length > 0 ? "row-start-2" : "row-start-1"}`}>
                      {e.goods.length > 0 && "for "}
                      {formatCoins(e.money)}
                    </span>
                  )}
                </li>
              );
            })}
          </ul>
        </section>
      ))}
    </div>
  );
};

export default ActionLogList;
