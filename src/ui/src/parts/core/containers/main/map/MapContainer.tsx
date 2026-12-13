import { useMemo, useState } from "react";
import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { build, getConvoys, getMap, getSettlements, getWeekStats } from "@/services/sim-service";
import { settlementWarnings } from "@/utils/settlement";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";
import LoadStatusContainer from "../../LoadStatusContainer";

interface MapContainerProps {
  onOpenSettlement: (settlementId: string) => void;
}

const MapContainer = ({ onOpenSettlement }: MapContainerProps) => {

  const { data: map, error } = useLoad(getMap);
  // The map is loaded once; what changes as buildings work (stockpiles, staff) and carts travel comes
  // from the small settlements and convoys calls, reloaded as days pass.
  const day = useDay();
  // How many orders to build the player gave: each shows at once, also while the game is paused.
  const [orders, setOrders] = useState(0);
  const { data: settlementRows } = useLoad(getSettlements, `${day} ${orders}`);
  const { data: convoys } = useLoad(getConvoys, day);
  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);
  const selectedSettlementId = map?.lands.find((l) => l.id === selectedLandId)?.settlementId ?? null;
  // Towns are judged by their last week; other time ranges are on the settlement's page.
  const { data: weekStats } = useLoad(getWeekStats, day);
  const warnings = useMemo<Record<string, string[]>>(() => {
    // Without what is on the road and the stats, towns would seem worse off than they are.
    if (!settlementRows || !weekStats || !convoys) return {};
    return Object.fromEntries(settlementRows.map((s) => [s.id, settlementWarnings(s, weekStats[s.id] ?? null, convoys)]));
  }, [settlementRows, weekStats, convoys]);

  if (!map) {
    return <LoadStatusContainer what="map" error={error} />;
  }

  const land = map.lands.find((l) => l.id === selectedLandId) ?? null;
  const settlement = settlementRows?.find((s) => s.id === selectedSettlementId) ?? null;

  return (
    <MapLayout
      map={<MapView map={map} warnings={warnings} selectedLandId={selectedLandId} onSelectLand={setSelectedLandId} />}
      right={
        land && (
          <LandPanel
            land={land}
            settlement={settlement}
            buildingStats={(settlement && weekStats?.[settlement.id]) ?? null}
            warnings={(settlement && warnings[settlement.id]) ?? []}
            onBuild={(settlementId, kindId, count) => void build(settlementId, kindId, count).then(() => setOrders((n) => n + 1))}
            onOpenSettlement={onOpenSettlement}
            onClose={() => setSelectedLandId(null)}
          />
        )
      }
      bottom={<ControlsHint hints={["Scroll to zoom", "drag to pan", "double-click to reset"]} />}
    />
  );
};

export default MapContainer;
