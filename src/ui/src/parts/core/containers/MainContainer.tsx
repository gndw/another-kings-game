import { useState } from "react";
import { DEFAULT_SCREEN, type ScreenId } from "@/constants/screens";
import FullPageTemplate from "../templates/FullPageTemplate/FullPageTemplate";
import GameTemplate from "../templates/GameTemplate/GameTemplate";
import LeftSideBarContainer from "./LeftSideBarContainer";
import TopBarContainer from "./TopBarContainer";
import MapContainer from "./main/map/MapContainer";
import KingdomsContainer from "./main/kingdoms/KingdomsContainer";
import LandsContainer from "./main/lands/LandsContainer";
import SettlementsContainer from "./main/settlements/SettlementsContainer";

/** The game shell. Each screen's container loads its own data through its own sim call. */
const MainContainer = () => {

  const [screen, setScreen] = useState<ScreenId>(DEFAULT_SCREEN);

  const renderScreen = () => {
    switch (screen) {
      case "map":
        return <MapContainer />;
      case "kingdoms":
        return <KingdomsContainer />;
      case "lands":
        return <LandsContainer />;
      case "settlements":
        return <SettlementsContainer />;
    }
  };

  return (
    <FullPageTemplate>
      <GameTemplate
        sidebar={<LeftSideBarContainer activeScreen={screen} onSelectScreen={setScreen} />}
        top={<TopBarContainer />}
      >
        {renderScreen()}
      </GameTemplate>
    </FullPageTemplate>
  );
};

export default MainContainer;
