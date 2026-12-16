import type { CoinsView } from "@/types";
import { formatCoins, formatNumber, formatShort } from "@/utils/format";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

interface CoinAmountsProps {
  coins: CoinsView[];
  /** Whether to shorten amounts, e.g. `1.23m`. Hovering still tells them in full. */
  isShort?: boolean;
}

/** Coins with a small icon for each currency, in its colour (`currencies.ron`), instead of its name. */
const CoinAmounts = ({ coins, isShort = false }: CoinAmountsProps) => {

  if (coins.length === 0) {
    return <span>nothing</span>;
  }

  return (
    <HoverInfo text={formatCoins(coins)}>
      <span className="inline-flex gap-2.5 tabular-nums">
        {coins.map((c) => (
          <span key={c.id} className="inline-flex items-center gap-1">
            <svg viewBox="0 0 12 12" className="size-2.5 shrink-0" role="img" aria-label={c.name}>
              <circle cx={6} cy={6} r={5.5} fill={c.color} stroke="currentColor" strokeOpacity={0.35} />
              <circle cx={6} cy={6} r={3} fill="none" stroke="currentColor" strokeOpacity={0.35} />
            </svg>
            {isShort ? formatShort(c.amount) : formatNumber(c.amount)}
          </span>
        ))}
      </span>
    </HoverInfo>
  );
};

export default CoinAmounts;
