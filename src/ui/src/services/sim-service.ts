import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, SettlementRowView, TradeView } from "../types";

export const getMap = () => invoke<MapView>("get_map");
export const getLands = () => invoke<LandRowView[]>("get_lands");
export const getSettlements = () => invoke<SettlementRowView[]>("get_settlements");
export const setReserveDays = (settlementId: string, days: number) => invoke<boolean>("set_reserve_days", { settlementId, days });
export const getTrade = () => invoke<TradeView>("get_trade");
export const makeAgreement = (fromId: string, toId: string, resourceId: string, rate: number, once = false) =>
  invoke<string | null>("make_agreement", { fromId, toId, resourceId, rate, once });
export const makeExport = (fromId: string, portTownId: string, resourceId: string, rate: number, once = false) =>
  invoke<string | null>("make_export", { fromId, portTownId, resourceId, rate, once });
export const setAgreementRate = (agreementId: string, rate: number) => invoke<boolean>("set_agreement_rate", { agreementId, rate });
export const endAgreement = (agreementId: string) => invoke<boolean>("end_agreement", { agreementId });
export const getKingdoms = () => invoke<KingdomRowView[]>("get_kingdoms");
export const getActionLog = (landId: string) => invoke<ActionLogEntryView[]>("get_action_log", { landId });
export const getBuildingStats = (settlementId: string, days: number) => invoke<BuildingStatsView[]>("get_building_stats", { settlementId, days });
export const getWeekStats = () => invoke<Record<string, BuildingStatsView[]>>("get_all_building_stats", { days: 7 });

export const getClock = () => invoke<ClockView>("get_clock");
export const setSpeed = (speed: number) => invoke<ClockView>("set_speed", { speed });
export const togglePause = () => invoke<ClockView>("toggle_pause");
export const onClock = (handler: (clock: ClockView) => void): Promise<UnlistenFn> =>
  listen<ClockView>("clock", (event) => handler(event.payload));
