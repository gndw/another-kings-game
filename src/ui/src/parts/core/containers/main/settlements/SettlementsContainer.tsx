import { useLoad } from "@/hooks/useLoad";
import { useMonth } from "@/hooks/useMonth";
import { getSettlements } from "@/services/sim-service";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import SettlementTable from "../../../components/level-2/SettlementTable/SettlementTable";
import LoadStatusContainer from "../../LoadStatusContainer";

const SettlementsContainer = () => {

  // Stockpiles and building statuses change on the first of each month.
  const { data, error } = useLoad(getSettlements, useMonth());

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
