import type { SettlementView } from "@/types";
import SettlementIcon from "../SettlementIcon/SettlementIcon";

interface SettlementCardProps {
  settlement: SettlementView | null;
}

const SettlementCard = ({ settlement }: SettlementCardProps) => {

  if (!settlement) {
    return <div className="text-sm text-muted-foreground">Unsettled land</div>;
  }

  return (
    <div className="flex items-center gap-2.5">
      <svg viewBox="-16 -16 32 32" width={32} height={32}>
        <SettlementIcon kind={settlement.kind} />
      </svg>
      <div>
        <div className="text-sm font-semibold">{settlement.name}</div>
        <div className="text-xs text-muted-foreground">{settlement.kind}</div>
      </div>
    </div>
  );
};

export default SettlementCard;
