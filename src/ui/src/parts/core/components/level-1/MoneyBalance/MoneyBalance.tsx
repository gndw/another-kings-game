import type { BalanceView, MoneyView } from "@/types";
import { balanceColor, formatChange, formatNumber, formatShort } from "@/utils/format";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

interface MoneyBalanceProps {
  balance: BalanceView;
}

const HEAD = "text-[10px] text-muted-foreground";

/** The icon of a coin, in its colour (`currencies.ron`). */
const CoinIcon = ({ coin }: { coin: MoneyView }) => (
  <svg viewBox="0 0 12 12" className="size-2.5 shrink-0" role="img" aria-label={coin.name}>
    <circle cx={6} cy={6} r={5.5} fill={coin.color} stroke="currentColor" strokeOpacity={0.35} />
    <circle cx={6} cy={6} r={3} fill="none" stroke="currentColor" strokeOpacity={0.35} />
  </svg>
);

/**
 * A town's money in its most valuable coin: the treasury, if its steward's office is there, and a day what its
 * buildings pay in wages, what its Market takes and what is left.
 */
const MoneyBalance = ({ balance }: MoneyBalanceProps) => {

  const { wages, market, treasury } = balance;
  // Whole coins: what is paid a day, and the treasury rounded down, so it never shows more than there is.
  const [paid, took] = [Math.round(wages.amount), Math.round(market.amount)];
  const net = took - paid;
  const held = Math.floor(treasury?.amount ?? 0);

  return (
    <div className="flex items-end justify-between gap-4 tabular-nums">
      {treasury ? (
        <HoverInfo text={`Treasury: ${formatNumber(held)} ${treasury.name.toLowerCase()}`}>
          <span className="inline-flex items-center gap-1 font-semibold">
            <CoinIcon coin={treasury} />
            {formatShort(held)}
          </span>
        </HoverInfo>
      ) : <span />}
      <div className="grid grid-cols-[auto_auto_auto] gap-x-4 text-right" title="A day">
        <span className={HEAD}>wages</span>
        <span className={HEAD}>market</span>
        <span className={HEAD}>balance</span>
        <span>{formatNumber(paid)}</span>
        <span>{formatNumber(took)}</span>
        <span className={`font-semibold ${balanceColor(net)}`}>{formatChange(net)}</span>
      </div>
    </div>
  );
};

export default MoneyBalance;
