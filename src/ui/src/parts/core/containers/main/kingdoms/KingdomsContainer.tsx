import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { getKingdoms } from "@/services/sim-service";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import KingdomTable from "../../../components/level-2/KingdomTable/KingdomTable";
import LoadStatusContainer from "../../LoadStatusContainer";

const KingdomsContainer = () => {

  // Treasuries change every day.
  const { data, error } = useLoad(getKingdoms, useDay());

  if (!data) {
    return <LoadStatusContainer what="kingdoms" error={error} />;
  }

  const kingdoms = [...data].sort((a, b) => a.name.localeCompare(b.name));

  return (
    <PageTemplate top={<PageTitle title="Kingdoms" subtitle={`${kingdoms.length} ${kingdoms.length === 1 ? "kingdom" : "kingdoms"}`} />}>
      <KingdomTable kingdoms={kingdoms} />
    </PageTemplate>
  );
};

export default KingdomsContainer;
