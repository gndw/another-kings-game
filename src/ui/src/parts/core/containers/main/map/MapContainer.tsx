import { useState } from "react";
import type { MapView as MapData } from "@/types";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import MapTitle from "../../../components/level-1/MapTitle/MapTitle";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";

interface MapContainerProps {
  map: MapData;
}

const MapContainer = ({ map }: MapContainerProps) => {

  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);

  const land = map.lands.find((l) => l.id === selectedLandId) ?? null;
  const settlement = land?.settlementId ? map.settlements.find((s) => s.id === land.settlementId) ?? null : null;

  return (
    <MapLayout
      map={<MapView map={map} selectedLandId={selectedLandId} onSelectLand={setSelectedLandId} />}
      top={<MapTitle title="The Varrow Isles" />}
      right={land && <LandPanel land={land} settlement={settlement} onClose={() => setSelectedLandId(null)} />}
      bottom={<ControlsHint hints={["Scroll to zoom", "drag to pan", "double-click to reset"]} />}
    />
  );
};

export default MapContainer;
