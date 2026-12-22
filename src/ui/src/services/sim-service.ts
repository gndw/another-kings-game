import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AgreementKind, AgreementPlan, AgreementView, ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, MigrationView, LandRowView, MapView, SettlementRowView, StockPlan, TownStockView, TradeView } from "../types";

export const getMap = () => invoke<MapView>("get_map");
export const getLands = () => invoke<LandRowView[]>("get_lands");
export const getSettlements = () => invoke<SettlementRowView[]>("get_settlements");
export const getTrade = (kingdomId: string, days: number) => invoke<TradeView | null>("get_trade", { kingdomId, days });
export const getAgreement = (resourceId: string, kind: AgreementKind, fromId: string, toId: string) =>
  invoke<AgreementView | null>("get_agreement", { resourceId, kind, fromId, toId });
export const setAgreement = (plan: AgreementPlan) => invoke<boolean>("set_agreement", { plan });
export const getTownStocks = (settlementId: string, days: number) => invoke<TownStockView[]>("get_town_stocks", { settlementId, days });
export const setTownStock = (settlementId: string, resourceId: string, plan: StockPlan) => invoke<boolean>("set_town_stock", { settlementId, resourceId, plan });
export const setPact = (kingdomId: string, otherId: string, on: boolean) => invoke<boolean>("set_pact", { kingdomId, otherId, on });
export const getKingdoms = () => invoke<KingdomRowView[]>("get_kingdoms");
export const getActionLog = (landId: string) => invoke<ActionLogEntryView[]>("get_action_log", { landId });
export const getBuildingStats = (settlementId: string, days: number) => invoke<BuildingStatsView[]>("get_building_stats", { settlementId, days });
export const getMigration = (settlementId: string, days: number) => invoke<MigrationView | null>("get_migration", { settlementId, days });
export const getWeekStats = () => invoke<Record<string, BuildingStatsView[]>>("get_all_building_stats", { days: 7 });

export const getClock = () => invoke<ClockView>("get_clock");
export const setSpeed = (speed: number) => invoke<ClockView>("set_speed", { speed });
export const togglePause = () => invoke<ClockView>("toggle_pause");
export const onClock = (handler: (clock: ClockView) => void): Promise<UnlistenFn> =>
  listen<ClockView>("clock", (event) => handler(event.payload));
