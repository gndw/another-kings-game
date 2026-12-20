import { useMemo } from "react";
import { SCREENS, type ScreenId } from "@/constants/screens";
import { useLoad } from "@/hooks/useLoad";
import { getSettlements } from "@/services/sim-service";
import NavTree, { type NavTreeGroup } from "../components/level-1/NavTree/NavTree";
import SideBar from "../components/level-2/SideBar/SideBar";

interface LeftSideBarContainerProps {
  activeScreen: ScreenId;
  onSelectScreen: (screen: ScreenId) => void;
  stockTownId: string | null;
  onSelectStockTown: (settlementId: string) => void;
}

const LeftSideBarContainer = ({ activeScreen, onSelectScreen, stockTownId, onSelectStockTown }: LeftSideBarContainerProps) => {

  const { data: settlements } = useLoad(getSettlements);
  const groups = useMemo<NavTreeGroup[]>(() => {
    const byKingdom = new Map<string, NavTreeGroup>();
    for (const s of settlements ?? []) {
      const id = s.kingdom?.id ?? "none";
      const group = byKingdom.get(id) ?? { id, label: s.kingdom?.name ?? "No kingdom", items: [] };
      group.items.push({ id: s.id, label: s.name });
      byKingdom.set(id, group);
    }
    return [...byKingdom.values()]
      .map((g) => ({ ...g, items: [...g.items].sort((a, b) => a.label.localeCompare(b.label)) }))
      .sort((a, b) => a.label.localeCompare(b.label));
  }, [settlements]);

  return (
    <SideBar
      options={SCREENS}
      activeId={activeScreen}
      onSelect={onSelectScreen}
      below={{ resources: <NavTree groups={groups} activeId={activeScreen === "resources" ? stockTownId : null} onSelect={onSelectStockTown} /> }}
    />
  );
};

export default LeftSideBarContainer;
