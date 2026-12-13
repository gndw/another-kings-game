import type { ActionLogEntryView } from "@/types";
import { formatCoins, formatDate, formatNumber } from "@/utils/format";

interface ActionLogListProps {
  /** Newest first. */
  entries: ActionLogEntryView[];
}

/** A short tag for what happened, and what (or whom) it happened to. */
const describe = (e: ActionLogEntryView): { tag: string; subject: string } => {
  switch (e.kind) {
    case "consumed":
      return { tag: "Used", subject: e.building };
    case "produced":
      return { tag: "Made", subject: e.building };
    case "rotted":
      return { tag: "Rotted", subject: e.building };
    case "paid":
      return { tag: "Paid", subject: "Wages" };
    case "hired":
      return { tag: "Hired", subject: `${formatNumber(e.workers ?? 0)} for ${e.building}` };
    case "letGo":
      return { tag: "Let go", subject: `${formatNumber(e.workers ?? 0)} from ${e.building}` };
    case "retailed":
      return { tag: "Sold", subject: "to households" };
    case "delivered":
      return { tag: "Moved", subject: `${e.building} → ${e.to ?? "?"}` };
    case "supplied":
      return { tag: "Moved", subject: `${e.building} → new ${e.to ?? "?"}` };
    case "built":
      return { tag: "Built", subject: `${formatNumber(e.count ?? 0)} ${e.building}` };
    case "shipped":
      return { tag: "Shipped", subject: `to ${e.otherSettlement ?? "?"}` };
    case "received":
      return { tag: "Received", subject: `from ${e.otherSettlement ?? "?"}` };
    case "sold":
      return { tag: "Sold", subject: `to ${e.otherKingdom ?? "overseas"}` };
    case "bought":
      return { tag: "Bought", subject: `from ${e.otherKingdom ?? "overseas"}` };
  }
};

/**
 * A land's action log, grouped by day, newest first. Each entry is one row: a tag for what
 * happened, what it happened to, and the goods, aligned on the right so amounts read down a column.
 * Trade stands out; everything else is muted.
 */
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
        <section key={day.key}>
          <h4 className="sticky top-0 bg-card py-0.5 text-[10px] font-semibold tracking-wider uppercase">{day.label}</h4>
          <ul className="grid grid-cols-[4.5rem_1fr_auto] gap-x-2 gap-y-0.5 text-[11px] tabular-nums">
            {day.entries.map((e, i) => {
              const { tag, subject } = describe(e);
              const trade = ["shipped", "received", "sold", "bought"].includes(e.kind);
              return (
                <li key={i} className={`col-span-3 grid grid-cols-subgrid ${trade ? "text-foreground" : "text-muted-foreground"}`}>
                  <span className="col-start-1 row-start-1 text-[10px] tracking-wider uppercase">{tag}</span>
                  <span className="col-start-2 row-start-1 truncate" title={subject}>{subject}</span>
                  <span className="col-start-3 row-start-1 text-right">
                    {e.goods.map((g) => (
                      <span key={g.id} className="block">
                        {formatNumber(g.amount)} {g.name}
                      </span>
                    ))}
                  </span>
                  {/* Sums are long: below the goods they span both columns, leaving room for names. */}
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
