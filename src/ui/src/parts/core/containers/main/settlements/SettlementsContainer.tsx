import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { getSettlements } from "@/services/sim-service";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import SettlementTable from "../../../components/level-2/SettlementTable/SettlementTable";
import LoadStatusContainer from "../../LoadStatusContainer";

interface SettlementsContainerProps {
  onOpenSettlement: (settlementId: string) => void;
}

const SettlementsContainer = ({ onOpenSettlement }: SettlementsContainerProps) => {

  // Stockpiles and households change every day.
  const { data, error } = useLoad(getSettlements, useDay());

  if (!data) {
    return <LoadStatusContainer what="settlements" error={error} />;
  }

  const settlements = [...data].sort((a, b) => a.name.localeCompare(b.name));

  return (
    <PageTemplate top={<PageTitle title="Settlements" subtitle={`${settlements.length} settlements`} />}>
      <SettlementTable settlements={settlements} onOpen={onOpenSettlement} />
    </PageTemplate>
  );
};

export default SettlementsContainer;
