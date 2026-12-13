import { useState } from "react";
import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { useBuildingStats } from "@/hooks/useBuildingStats";
import { DEFAULT_TIME_RANGE } from "@/constants/timeRanges";
import { getConvoys, getMap, getSettlements } from "@/services/sim-service";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";
import LoadStatusContainer from "../../LoadStatusContainer";

interface MapContainerProps {
  onOpenSettlement: (settlementId: string) => void;
}

const MapContainer = ({ onOpenSettlement }: MapContainerProps) => {

  const { data: map, error } = useLoad(getMap);
  // The map is loaded once; what changes as buildings work (stockpiles, staff) and carts travel comes
  // from the small settlements and convoys calls, reloaded as days pass.
  const day = useDay();
  const { data: settlementRows } = useLoad(getSettlements, day);
  const convoys = useLoad(getConvoys, day).data ?? [];
  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);
  // What the selected land's buildings did over the chosen time range, reloaded as days pass.
  const [timeRange, setTimeRange] = useState(DEFAULT_TIME_RANGE);
  const selectedSettlementId = map?.lands.find((l) => l.id === selectedLandId)?.settlementId ?? null;
  const buildingStats = useBuildingStats(selectedSettlementId, timeRange.days);

  if (!map) {
    return <LoadStatusContainer what="map" error={error} />;
  }

  const land = map.lands.find((l) => l.id === selectedLandId) ?? null;
  const settlement = settlementRows?.find((s) => s.id === selectedSettlementId) ?? null;

  return (
    <MapLayout
      map={<MapView map={map} convoys={convoys} selectedLandId={selectedLandId} onSelectLand={setSelectedLandId} />}
      right={
        land && (
          <LandPanel
            land={land}
            settlement={settlement}
            buildingStats={buildingStats}
            convoys={convoys}
            timeRange={timeRange}
            onTimeRangeChange={setTimeRange}
            onOpenSettlement={onOpenSettlement}
            onClose={() => setSelectedLandId(null)}
          />
        )
      }
      bottom={<ControlsHint hints={["Scroll to zoom", "drag to pan", "double-click to reset"]} />}
    />
  );
};

export default MapContainer;
