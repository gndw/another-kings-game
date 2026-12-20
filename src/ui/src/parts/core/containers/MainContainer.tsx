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
import ResourcesContainer from "./main/resources/ResourcesContainer";
import TradeContainer from "./main/trade/TradeContainer";

const MainContainer = () => {

  const [screen, setScreen] = useState<ScreenId>(DEFAULT_SCREEN);
  const [settlementId, setSettlementId] = useState<string | null>(null);
  const [stockTownId, setStockTownId] = useState<string | null>(null);

  const selectScreen = (screen: ScreenId) => {
    setScreen(screen);
    setSettlementId(null);
  };

  const openStock = (id: string) => {
    setScreen("resources");
    setStockTownId(id);
  };

  const openSettlement = (id: string) => {
    setScreen("settlements");
    setSettlementId(id);
  };

  const renderScreen = () => {
    switch (screen) {
      case "map":
        return <MapContainer onOpenSettlement={openSettlement} onOpenStock={openStock} />;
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
      case "resources":
        return <ResourcesContainer settlementId={stockTownId} />;
      case "trade":
        return <TradeContainer />;
    }
  };

  return (
    <FullPageTemplate>
      <GameTemplate
        sidebar={<LeftSideBarContainer activeScreen={screen} onSelectScreen={selectScreen} stockTownId={stockTownId} onSelectStockTown={openStock} />}
        top={<TopBarContainer />}
      >
        {renderScreen()}
      </GameTemplate>
    </FullPageTemplate>
  );
};

export default MainContainer;
