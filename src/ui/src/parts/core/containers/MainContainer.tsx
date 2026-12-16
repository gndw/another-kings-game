import { useState } from "react";
import { DEFAULT_SCREEN, type ScreenId } from "@/constants/screens";
import FullPageTemplate from "../templates/FullPageTemplate/FullPageTemplate";
import GameTemplate from "../templates/GameTemplate/GameTemplate";
import LeftSideBarContainer from "./LeftSideBarContainer";
import TopBarContainer from "./TopBarContainer";
import MapContainer from "./main/map/MapContainer";
import KingdomsContainer from "./main/kingdoms/KingdomsContainer";
import LandsContainer from "./main/lands/LandsContainer";
import SettlementContainer from "./main/settlements/SettlementContainer";
import SettlementsContainer from "./main/settlements/SettlementsContainer";
import TradeContainer from "./main/trade/TradeContainer";

/** The game shell. Each screen's container loads its own data through its own sim call. */
const MainContainer = () => {

  const [screen, setScreen] = useState<ScreenId>(DEFAULT_SCREEN);
  // The settlement whose page the settlements screen shows; null for the list.
  const [settlementId, setSettlementId] = useState<string | null>(null);

  const selectScreen = (screen: ScreenId) => {
    setScreen(screen);
    setSettlementId(null);
  };

  const openSettlement = (id: string) => {
    setScreen("settlements");
    setSettlementId(id);
  };

  const renderScreen = () => {
    switch (screen) {
      case "map":
        return <MapContainer onOpenSettlement={openSettlement} />;
      case "kingdoms":
        return <KingdomsContainer />;
      case "lands":
        return <LandsContainer />;
      case "settlements":
        return settlementId ? (
          <SettlementContainer settlementId={settlementId} onBack={() => setSettlementId(null)} />
        ) : (
          <SettlementsContainer onOpenSettlement={openSettlement} />
        );
      case "trade":
        return <TradeContainer />;
    }
  };

  return (
    <FullPageTemplate>
      <GameTemplate
        sidebar={<LeftSideBarContainer activeScreen={screen} onSelectScreen={selectScreen} />}
        top={<TopBarContainer />}
      >
        {renderScreen()}
      </GameTemplate>
    </FullPageTemplate>
  );
};

export default MainContainer;
