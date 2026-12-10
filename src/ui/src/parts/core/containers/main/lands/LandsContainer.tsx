import { useLoad } from "@/hooks/useLoad";
import { getLands } from "@/services/sim-service";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import LandTable from "../../../components/level-2/LandTable/LandTable";
import LoadStatusContainer from "../../LoadStatusContainer";

const LandsContainer = () => {

  const { data, error } = useLoad(getLands);

  if (!data) {
    return <LoadStatusContainer what="lands" error={error} />;
  }

  const lands = [...data].sort((a, b) => a.name.localeCompare(b.name));

  return (
    <PageTemplate top={<PageTitle title="Lands" subtitle={`${lands.length} lands`} />}>
      <LandTable lands={lands} />
    </PageTemplate>
  );
};

export default LandsContainer;
