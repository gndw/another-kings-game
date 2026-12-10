import { useEffect, useState } from "react";
import { getMap } from "@/services/sim-service";
import type { MapView } from "@/types";
import FullPageTemplate from "../templates/FullPageTemplate/FullPageTemplate";
import CenterTemplate from "../templates/CenterTemplate/CenterTemplate";
import StatusMessage from "../components/level-1/StatusMessage/StatusMessage";
import MapContainer from "./main/map/MapContainer";

const MainContainer = () => {

  const [map, setMap] = useState<MapView | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getMap().then(setMap, (e) => setError(String(e)));
  }, []);

  if (!map) {
    return (
      <FullPageTemplate>
        <CenterTemplate padding={32}>
          {error
            ? <StatusMessage error message={`Failed to load map: ${error}`} />
            : <StatusMessage loading message="Loading map…" />}
        </CenterTemplate>
      </FullPageTemplate>
    );
  }

  return (
    <FullPageTemplate>
      <MapContainer map={map} />
    </FullPageTemplate>
  );
};

export default MainContainer;
