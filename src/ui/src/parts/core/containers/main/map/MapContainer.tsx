import { useState } from "react";
import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { useActionLog } from "@/hooks/useActionLog";
import { useBuildingStats } from "@/hooks/useBuildingStats";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { getMap, getSettlements } from "@/services/sim-service";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";
import LoadStatusContainer from "../../LoadStatusContainer";

const MapContainer = () => {

  const { data: map, error } = useLoad(getMap);
  // The map is loaded once; what changes as buildings work (stockpiles, staff) comes
  // from the small settlements call, reloaded as days pass.
  const { data: settlementRows } = useLoad(getSettlements, useDay());
  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);
  // What happened on the selected land, reloaded as days pass.
  const actionLog = useActionLog(selectedLandId);
  // What its settlement's buildings did over the chosen time range, likewise.
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const selectedSettlementId = map?.lands.find((l) => l.id === selectedLandId)?.settlementId ?? null;
  const buildingStats = useBuildingStats(selectedSettlementId, timeRange.days);

  if (!map) {
    return <LoadStatusContainer what="map" error={error} />;
  }

  const land = map.lands.find((l) => l.id === selectedLandId) ?? null;
  const settlement = land?.settlementId ? map.settlements.find((s) => s.id === land.settlementId) ?? null : null;
  const settlementRow = settlement ? settlementRows?.find((s) => s.id === settlement.id) ?? null : null;

  return (
    <MapLayout
      map={<MapView map={map} selectedLandId={selectedLandId} onSelectLand={setSelectedLandId} />}
      right={
        land && (
          <LandPanel
            land={land}
            settlement={settlement}
            settlementState={settlementRow}
            buildingStats={buildingStats}
            timeRange={timeRange}
            onTimeRangeChange={setTimeRange}
            actionLog={actionLog}
            onClose={() => setSelectedLandId(null)}
          />
        )
      }
      bottom={<ControlsHint hints={["Scroll to zoom", "drag to pan", "double-click to reset"]} />}
    />
  );
};

export default MapContainer;
