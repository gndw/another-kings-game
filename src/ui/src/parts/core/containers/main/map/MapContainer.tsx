import { useMemo, useState } from "react";
import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { useHoverPanel } from "@/hooks/useHoverPanel";
import { endAgreement, getMap, getSettlements, getTrade, getWeekStats, makeAgreement, setAgreementRate, setReserveDays, setStorageShare } from "@/services/sim-service";
import { settlementWarnings, storeRows, tradeDemand, tradeSurplus } from "@/utils/settlement";
import { agreementsOf } from "@/utils/trade";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import BuildingPanel from "../../../components/level-2/BuildingPanel/BuildingPanel";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";
import LoadStatusContainer from "../../LoadStatusContainer";

interface MapContainerProps {
  onOpenSettlement: (settlementId: string) => void;
}

const MapContainer = ({ onOpenSettlement }: MapContainerProps) => {

  const { data: map, error } = useLoad(getMap);
  // The map is loaded once; what changes as buildings work (stockpiles, staff) comes
  // from the small settlements call, reloaded as days pass.
  const day = useDay();
  // Counts the policies changed, to reload them at once, also while the game is paused.
  const [policyChanges, setPolicyChanges] = useState(0);
  const { data: settlementRows } = useLoad(getSettlements, `${day}/${policyChanges}`);
  const { data: trade } = useLoad(getTrade, `${day}/${policyChanges}`);
  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);
  const buildingPanel = useHoverPanel();
  const selectedSettlementId = map?.lands.find((l) => l.id === selectedLandId)?.settlementId ?? null;
  // Towns are judged by their last week; other time ranges are on the settlement's page.
  const { data: weekStats } = useLoad(getWeekStats, day);
  const warnings = useMemo<Record<string, string[]>>(() => {
    // Without the stats, towns would seem worse off than they are.
    if (!settlementRows || !weekStats) return {};
    return Object.fromEntries(settlementRows.map((s) => [s.id, settlementWarnings(s, weekStats[s.id] ?? null, trade?.agreements)]));
  }, [settlementRows, weekStats, trade]);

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

  const reloadAfter = (change: Promise<unknown>) => {
    change.then(() => setPolicyChanges((n) => n + 1));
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
            stats={weekStats?.[settlement.id]?.find((s) => s.kindId === building.kind.id) ?? null}
            ground={land?.grounds.find((g) => g.id === building.groundId) ?? null}
            stores={storeRows(settlement, null)}
            surplus={tradeSurplus(settlement, settlementRows ?? [])}
            demand={tradeDemand(settlement, settlementRows ?? [])}
            agreements={agreementsOf(trade?.agreements ?? [], settlement.id)}
            settlementId={settlement.id}
            onAgreeToSend={(resourceId, townId, rate) => reloadAfter(makeAgreement(settlement.id, townId, resourceId, rate))}
            onAgreeToGet={(resourceId, townId, rate) => reloadAfter(makeAgreement(townId, settlement.id, resourceId, rate))}
            onSetAgreementRate={(id, rate) => reloadAfter(setAgreementRate(id, rate))}
            onEndAgreement={(id) => reloadAfter(endAgreement(id))}
            onSetReserveDays={(days) => reloadAfter(setReserveDays(settlement.id, days))}
            onSetStorageShare={(resourceId, percent) => reloadAfter(setStorageShare(settlement.id, resourceId, percent))}
            onEditing={buildingPanel.setEditing}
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
