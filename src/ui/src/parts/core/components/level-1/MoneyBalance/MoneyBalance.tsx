import type { BalanceView } from "@/types";
import { formatMoney } from "@/utils/format";

interface MoneyBalanceProps {
  balance: BalanceView;
}

const HEAD = "text-[10px] text-muted-foreground";

/** A town's money a day, in its most valuable coin: what its buildings pay in wages, what its Market takes, and what is left. */
const MoneyBalance = ({ balance }: MoneyBalanceProps) => {

  const { wages, market } = balance;
  const net = market.amount - wages.amount;
  const shown = Math.round(net * 100) / 100;
  const verdict = shown > 0 ? "gains" : shown < 0 ? "loses" : "even";

  return (
    <div className="grid grid-cols-[1fr_auto_auto_auto_auto] gap-x-4 gap-y-0.5 text-right tabular-nums">
      <span className={`col-start-2 ${HEAD}`}>wages</span>
      <span className={HEAD}>market</span>
      <span className={HEAD}>balance</span>
      <span />
      <span className="inline-flex items-center gap-1 text-left font-semibold">
        <svg viewBox="0 0 12 12" className="size-2.5 shrink-0" role="img" aria-label={wages.name}>
          <circle cx={6} cy={6} r={5.5} fill={wages.color} stroke="currentColor" strokeOpacity={0.35} />
          <circle cx={6} cy={6} r={3} fill="none" stroke="currentColor" strokeOpacity={0.35} />
        </svg>
        {wages.name}
      </span>
      <span>{wages.amount > 0 ? `−${formatMoney(wages.amount)}` : "–"}</span>
      <span>{market.amount > 0 ? `+${formatMoney(market.amount)}` : "–"}</span>
      <span>{shown > 0 ? "+" : shown < 0 ? "−" : ""}{formatMoney(Math.abs(shown))}</span>
      <span className={verdict === "loses" ? "font-semibold" : "text-muted-foreground"}>{verdict}</span>
    </div>
  );
};

export default MoneyBalance;
