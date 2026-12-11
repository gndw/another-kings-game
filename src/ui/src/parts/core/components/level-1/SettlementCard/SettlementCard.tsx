import type { SettlementView } from "@/types";
import SettlementIcon from "../SettlementIcon/SettlementIcon";

interface SettlementCardProps {
  settlement: SettlementView | null;
}

const SettlementCard = ({ settlement }: SettlementCardProps) => {

  if (!settlement) {
    return <div className="text-muted-foreground">Unsettled land</div>;
  }

  return (
    <div className="flex items-center gap-2">
      <svg viewBox="-16 -16 32 32" width={22} height={22}>
        <SettlementIcon />
      </svg>
      <div className="font-semibold">{settlement.name}</div>
    </div>
  );
};

export default SettlementCard;
