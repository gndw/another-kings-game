import { formatNumber } from "@/utils/format";
import type { CartsView } from "@/types";

interface CartSummaryProps {
  /** The town's carts; null if it has none. */
  carts: CartsView | null;
}

/** How many carts a town has, and how many of them are on the road to other towns and back. */
const CartSummary = ({ carts }: CartSummaryProps) => {

  if (carts === null) {
    return <div className="text-muted-foreground">No carts to send to other towns</div>;
  }

  return (
    <div className="font-semibold tabular-nums">
      {formatNumber(carts.count)} cart{carts.count === 1 ? "" : "s"} · {formatNumber(carts.away)} on the road · {formatNumber(Math.max(carts.count - carts.away, 0))} idle
    </div>
  );
};

export default CartSummary;
