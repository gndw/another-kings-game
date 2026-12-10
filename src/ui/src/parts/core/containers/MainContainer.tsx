import { useEffect, useState } from "react";
import { DEFAULT_SCREEN, type ScreenId } from "@/constants/screens";
import { getMap } from "@/services/sim-service";
import type { MapView } from "@/types";
import FullPageTemplate from "../templates/FullPageTemplate/FullPageTemplate";
import CenterTemplate from "../templates/CenterTemplate/CenterTemplate";
import GameTemplate from "../templates/GameTemplate/GameTemplate";
import StatusMessage from "../components/level-1/StatusMessage/StatusMessage";
import LeftSideBarContainer from "./LeftSideBarContainer";
import MapContainer from "./main/map/MapContainer";

const MainContainer = () => {

  // Static geometry: loaded once here, so switching screens never refetches it.
  const [map, setMap] = useState<MapView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [screen, setScreen] = useState<ScreenId>(DEFAULT_SCREEN);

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

  const renderScreen = () => {
    switch (screen) {
      case "map":
        return <MapContainer map={map} />;
    }
  };

  return (
    <FullPageTemplate>
      <GameTemplate sidebar={<LeftSideBarContainer activeScreen={screen} onSelectScreen={setScreen} />}>
        {renderScreen()}
      </GameTemplate>
    </FullPageTemplate>
  );
};

export default MainContainer;
