import { useMemo, useState } from "react";
import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { useHoverPanel } from "@/hooks/useHoverPanel";
import { getMap, getSettlements, getWeekStats } from "@/services/sim-service";
import { settlementWarnings, storeRows, subBuildingsOf } from "@/utils/settlement";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import BuildingPanel from "../../../components/level-2/BuildingPanel/BuildingPanel";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";
import LoadStatusContainer from "../../LoadStatusContainer";
import { Button } from "@/parts/core/components/ui/button";

interface MapContainerProps {
  onOpenSettlement: (settlementId: string) => void;
  onOpenStock: (settlementId: string) => void;
}

const MapContainer = ({ onOpenSettlement, onOpenStock }: MapContainerProps) => {

  const { data: map, error } = useLoad(getMap);
  const day = useDay();
  const { data: settlementRows } = useLoad(getSettlements, day);
  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);
  const buildingPanel = useHoverPanel();
  const selectedSettlementId = map?.lands.find((l) => l.id === selectedLandId)?.settlementId ?? null;
  const { data: weekStats } = useLoad(getWeekStats, day);
  const warnings = useMemo<Record<string, string[]>>(() => {
    if (!settlementRows || !weekStats) return {};
    return Object.fromEntries(settlementRows.map((s) => [s.id, settlementWarnings(s, weekStats[s.id] ?? null)]));
  }, [settlementRows, weekStats]);

  if (!map) {
    return <LoadStatusContainer what="map" error={error} />;
  }

  const land = map.lands.find((l) => l.id === selectedLandId) ?? null;
  const settlement = settlementRows?.find((s) => s.id === selectedSettlementId) ?? null;
  const building = settlement?.buildings.find((b) => b.kind.id === buildingPanel.openId) ?? null;

  const selectLand = (landId: string | null) => {
    buildingPanel.close();
    setSelectedLandId(landId);
  };

  return (
    <MapLayout
      map={<MapView map={map} warnings={warnings} selectedLandId={selectedLandId} onSelectLand={selectLand} />}
      right={
        land && (
          <LandPanel
            land={land}
            settlement={settlement}
            buildingStats={(settlement && weekStats?.[settlement.id]) ?? null}
            warnings={(settlement && warnings[settlement.id]) ?? []}
            onOpenSettlement={onOpenSettlement}
            openBuildingId={building?.kind.id ?? null}
            onEnterBuilding={buildingPanel.enter}
            onLeaveBuilding={buildingPanel.leave}
            onClose={() => selectLand(null)}
          />
        )
      }
      rightDetail={
        settlement &&
        building && (
          <BuildingPanel
            key={`${settlement.id}/${building.kind.id}`}
            building={building}
            subBuildings={subBuildingsOf(building, settlement.buildings)}
            stats={weekStats?.[settlement.id] ?? null}
            ground={land?.grounds.find((g) => g.id === (subBuildingsOf(building, settlement.buildings)[0] ?? building).groundId) ?? null}
            stores={storeRows(settlement, null)}
            supply={settlement.supply}
            tradeRules={
              (subBuildingsOf(building, settlement.buildings)[0] ?? building).trades && (
                <Button variant="outline" size="xs" className="self-start text-xs" onClick={() => onOpenStock(settlement.id)}>
                  Open {settlement.name}'s stock and trade
                </Button>
              )
            }
            onMouseEnter={buildingPanel.enterPanel}
            onMouseLeave={buildingPanel.leave}
          />
        )
      }
      rightDetailTop={buildingPanel.anchorY}
      bottom={<ControlsHint hints={["Scroll to zoom", "drag to pan", "double-click to reset"]} />}
    />
  );
};

export default MapContainer;
