import { useMemo, useState } from "react";
import { useLoad } from "@/hooks/useLoad";
import { useDay } from "@/hooks/useDay";
import { useHoverPanel } from "@/hooks/useHoverPanel";
import { endAgreement, getMap, getSettlements, getTrade, getWeekStats, makeAgreement, makeExport, setReserveDays } from "@/services/sim-service";
import { draftAgreement } from "@/utils/agreement";
import { settlementWarnings, storeRows, subBuildingsOf, tradeDemand, tradeSurplus } from "@/utils/settlement";
import { agreementsOf } from "@/utils/trade";
import MapLayout from "../../../templates/MapLayout/MapLayout";
import MapView from "../../../components/level-2/MapView/MapView";
import AgreementContract from "../../../components/level-2/AgreementContract/AgreementContract";
import BuildingPanel from "../../../components/level-2/BuildingPanel/BuildingPanel";
import LandPanel from "../../../components/level-2/LandPanel/LandPanel";
import ControlsHint from "../../../components/level-1/ControlsHint/ControlsHint";
import LoadStatusContainer from "../../LoadStatusContainer";

const MAX_RATE = 100000;

interface Drafting {
  fromId: string;
  toId: string;
  resourceId: string;
  isExport?: boolean;
  shipmentId?: string;
  isChoosing?: boolean;
}

interface MapContainerProps {
  onOpenSettlement: (settlementId: string) => void;
}

const MapContainer = ({ onOpenSettlement }: MapContainerProps) => {

  const { data: map, error } = useLoad(getMap);
  const day = useDay();
  const [policyChanges, setPolicyChanges] = useState(0);
  const { data: settlementRows } = useLoad(getSettlements, `${day}/${policyChanges}`);
  const { data: trade } = useLoad(getTrade, `${day}/${policyChanges}`);
  const [selectedLandId, setSelectedLandId] = useState<string | null>(null);
  const buildingPanel = useHoverPanel();
  const [drafting, setDrafting] = useState<Drafting | null>(null);
  const selectedSettlementId = map?.lands.find((l) => l.id === selectedLandId)?.settlementId ?? null;
  const { data: weekStats } = useLoad(getWeekStats, day);
  const warnings = useMemo<Record<string, string[]>>(() => {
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

  const draft = (id: Drafting | null) => {
    setDrafting(id);
    buildingPanel.setEditing(id !== null);
  };

  return (
    <>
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
              surplus={tradeSurplus(settlement, settlementRows ?? [])}
              demand={tradeDemand(settlement, settlementRows ?? [])}
              agreements={agreementsOf(trade?.agreements ?? [], settlement.id)}
              settlementId={settlement.id}
              onDraftToSend={(resourceId, townId) => draft({ fromId: settlement.id, toId: townId, resourceId })}
              onDraftToGet={(resourceId, townId) => draft({ fromId: townId, toId: settlement.id, resourceId })}
              onDraftExport={(resourceId, portTownId) => draft({ fromId: settlement.id, toId: portTownId, resourceId, isExport: true })}
              onSendGoods={() => {
                const others = (settlementRows ?? []).filter((s) => s.id !== settlement.id);
                const nearest = others.sort((x, y) => (settlement.daysTo[x.id] ?? Infinity) - (settlement.daysTo[y.id] ?? Infinity))[0];
                const good = settlement.stockpile.goods.find((g) => g.amount > 0);
                if (nearest && good) draft({ fromId: settlement.id, toId: nearest.id, resourceId: good.id, isChoosing: true });
              }}
              onOpenAgreement={(a) => draft({ fromId: a.from.id, toId: a.to.id, resourceId: a.resource.id, isExport: a.export, shipmentId: a.once ? a.id : undefined })}
              onSetReserveDays={(days) => reloadAfter(setReserveDays(settlement.id, days))}
              onEditing={buildingPanel.setEditing}
              onMouseEnter={buildingPanel.enterPanel}
              onMouseLeave={buildingPanel.leave}
            />
          )
        }
        rightDetailTop={buildingPanel.anchorY}
        bottom={<ControlsHint hints={["Scroll to zoom", "drag to pan", "double-click to reset"]} />}
      />
      <AgreementContract
        draft={drafting && settlementRows ? draftAgreement(drafting.fromId, drafting.toId, drafting.resourceId, settlementRows, trade ?? null, drafting.isExport, drafting.shipmentId) : null}
        maxRate={MAX_RATE}
        onAgree={(amount, once) => {
          if (drafting) reloadAfter((drafting.isExport ? makeExport : makeAgreement)(drafting.fromId, drafting.toId, drafting.resourceId, amount, once));
          draft(null);
        }}
        onEnd={(agreementId) => {
          reloadAfter(endAgreement(agreementId));
          draft(null);
        }}
        onCancel={() => draft(null)}
        startOnce={drafting?.isChoosing}
        choices={
          drafting?.isChoosing && settlementRows
            ? {
                towns: settlementRows.filter((s) => s.id !== drafting.fromId).map((s) => ({ id: s.id, name: s.name })).sort((x, y) => x.name.localeCompare(y.name)),
                goods: (settlementRows.find((s) => s.id === drafting.fromId)?.stockpile.goods ?? []).filter((g) => g.amount > 0).map((g) => ({ id: g.id, name: g.name })),
                onPick: (toId, resourceId) => setDrafting({ ...drafting, toId, resourceId }),
              }
            : undefined
        }
      />
    </>
  );
};

export default MapContainer;
