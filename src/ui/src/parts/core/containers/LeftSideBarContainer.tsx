import { SCREENS, type ScreenId } from "@/constants/screens";
import SideBar from "../components/level-2/SideBar/SideBar";

interface LeftSideBarContainerProps {
  activeScreen: ScreenId;
  onSelectScreen: (screen: ScreenId) => void;
}

const LeftSideBarContainer = ({ activeScreen, onSelectScreen }: LeftSideBarContainerProps) => {

  return <SideBar options={SCREENS} activeId={activeScreen} onSelect={onSelectScreen} />;
};

export default LeftSideBarContainer;
