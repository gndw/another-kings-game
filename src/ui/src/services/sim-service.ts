import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ActionLogEntryView, BuildingStatsView, ClockView, KingdomRowView, LandRowView, MapView, SettlementRowView, TradeView } from "../types";

export const getMap = () => invoke<MapView>("get_map");
export const getLands = () => invoke<LandRowView[]>("get_lands");
export const getSettlements = () => invoke<SettlementRowView[]>("get_settlements");
/** Set how many days of its needs a settlement keeps in reserve, from 1 to `ReserveView.maxDays`. */
export const setReserveDays = (settlementId: string, days: number) => invoke<boolean>("set_reserve_days", { settlementId, days });
/** Keep a percentage of a settlement's storehouses for one resource alone, at most what the others leave. */
/** Every trade agreement and every wagon. */
export const getTrade = () => invoke<TradeView>("get_trade");
/** Agree that one town sends another `rate` of a resource a day, or change the rate of the agreement they have for it. Resolves to its id. */
/** With `once`, `rate` is sent just once, as a shipment of its own. */
export const makeAgreement = (fromId: string, toId: string, resourceId: string, rate: number, once = false) =>
  invoke<string | null>("make_agreement", { fromId, toId, resourceId, rate, once });
export const makeExport = (fromId: string, portTownId: string, resourceId: string, rate: number, once = false) =>
  invoke<string | null>("make_export", { fromId, portTownId, resourceId, rate, once });
export const setAgreementRate = (agreementId: string, rate: number) => invoke<boolean>("set_agreement_rate", { agreementId, rate });
/** End an agreement; what wagons carry for it still comes in. */
export const endAgreement = (agreementId: string) => invoke<boolean>("end_agreement", { agreementId });
export const getKingdoms = () => invoke<KingdomRowView[]>("get_kingdoms");
/** What happened on a land, newest first (the most recent few hundred entries). */
export const getActionLog = (landId: string) => invoke<ActionLogEntryView[]>("get_action_log", { landId });
/** What each building of a settlement did over the last `days` days (at most a year). */
export const getBuildingStats = (settlementId: string, days: number) => invoke<BuildingStatsView[]>("get_building_stats", { settlementId, days });
/** What the buildings of every settlement did over the last week, by the settlement's id: what the map judges towns by. */
export const getWeekStats = () => invoke<Record<string, BuildingStatsView[]>>("get_all_building_stats", { days: 7 });

export const getClock = () => invoke<ClockView>("get_clock");
/** `speed` must be one of `ClockView.speeds`; the sim ignores anything else. */
export const setSpeed = (speed: number) => invoke<ClockView>("set_speed", { speed });
export const togglePause = () => invoke<ClockView>("toggle_pause");
/** Called with the new clock after every batch of ticks. Resolves to the function that stops listening. */
export const onClock = (handler: (clock: ClockView) => void): Promise<UnlistenFn> =>
  listen<ClockView>("clock", (event) => handler(event.payload));
