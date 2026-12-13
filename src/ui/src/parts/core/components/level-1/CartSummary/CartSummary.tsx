import { formatNumber } from "@/utils/format";
import type { Cartage } from "@/utils/settlement";

interface CartSummaryProps {
  /** What the town's carts do; null if it has none. */
  cartage: Cartage | null;
}

/** How a town's goods get around: what its carts did today, what still waits for them, and how full the market's shelves are. */
const CartSummary = ({ cartage }: CartSummaryProps) => {

  if (cartage === null) {
    return <div className="text-muted-foreground">No carts: nothing moves</div>;
  }

  return (
    <div className="flex flex-col gap-0.5 tabular-nums">
      <div className="font-semibold">
        {formatNumber(cartage.count)} cart{cartage.count === 1 ? "" : "s"} · {formatNumber(cartage.away)} on the road · {formatNumber(cartage.idle)} idle
        {cartage.hired > 0 && <span className="font-normal"> · {formatNumber(cartage.hired)} hired for now</span>}
      </div>
      <div className="text-muted-foreground">
        {cartage.errands.map((e) => `${formatNumber(e.carts)} ${e.name}`).join(" · ") || "Nothing to carry in town"}
      </div>
      {cartage.waiting.map((w) => (
        <div key={w.key} className="flex items-baseline justify-between gap-3">
          <span>
            <span className="font-semibold">{w.building}</span> {formatNumber(w.amount)} {w.good.toLowerCase()} waiting
          </span>
          <span className="text-right text-muted-foreground">
            {w.days === null ? "no room in stores" : `${formatNumber(w.days)} day${w.days === 1 ? "" : "s"} to clear`}
          </span>
        </div>
      ))}
      {cartage.shelves && (
        <div className="flex items-baseline justify-between gap-3">
          <span className="font-semibold">Market shelves</span>
          <span className="text-right text-muted-foreground">
            {formatNumber(cartage.shelves.used)} / {formatNumber(cartage.shelves.capacity)} filled
          </span>
        </div>
      )}
    </div>
  );
};

export default CartSummary;
