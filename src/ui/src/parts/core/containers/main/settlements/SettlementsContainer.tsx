import { useLoad } from "@/hooks/useLoad";
import { getSettlements } from "@/services/sim-service";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import SettlementTable from "../../../components/level-2/SettlementTable/SettlementTable";
import LoadStatusContainer from "../../LoadStatusContainer";

const SettlementsContainer = () => {

  const { data, error } = useLoad(getSettlements);

  if (!data) {
    return <LoadStatusContainer what="settlements" error={error} />;
  }

  const settlements = [...data].sort((a, b) => a.name.localeCompare(b.name));

  return (
    <PageTemplate top={<PageTitle title="Settlements" subtitle={`${settlements.length} settlements`} />}>
      <SettlementTable settlements={settlements} />
    </PageTemplate>
  );
};

export default SettlementsContainer;
