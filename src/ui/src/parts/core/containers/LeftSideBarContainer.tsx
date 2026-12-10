import { SCREENS, type ScreenId } from "@/constants/screens";
import SideBar from "../components/level-2/SideBar/SideBar";

interface LeftSideBarContainerProps {
  activeScreen: ScreenId;
  onSelectScreen: (screen: ScreenId) => void;
}

/** Lists the screens from `constants/screens` and reports which one the player picks. */
const LeftSideBarContainer = ({ activeScreen, onSelectScreen }: LeftSideBarContainerProps) => {

  return <SideBar options={SCREENS} activeId={activeScreen} onSelect={onSelectScreen} />;
};

export default LeftSideBarContainer;
