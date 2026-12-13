import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ActionLogEntryView, BuildingStatsView, ClockView, ConvoyView, KingdomRowView, LandRowView, MapView, SettlementRowView } from "../types";

export const getMap = () => invoke<MapView>("get_map");
export const getLands = () => invoke<LandRowView[]>("get_lands");
export const getSettlements = () => invoke<SettlementRowView[]>("get_settlements");
/** The carts on the road between towns, now. */
export const getConvoys = () => invoke<ConvoyView[]>("get_convoys");
export const getKingdoms = () => invoke<KingdomRowView[]>("get_kingdoms");
/** What happened on a land, newest first (the most recent few hundred entries). */
export const getActionLog = (landId: string) => invoke<ActionLogEntryView[]>("get_action_log", { landId });
/** What each building of a settlement did over the last `days` days (at most a year). */
export const getBuildingStats = (settlementId: string, days: number) => invoke<BuildingStatsView[]>("get_building_stats", { settlementId, days });
/** What the buildings of every settlement did over the last week, by the settlement's id: what the map judges towns by. */
export const getWeekStats = () => invoke<Record<string, BuildingStatsView[]>>("get_all_building_stats", { days: 7 });
/** Order `count` more of a building a settlement has; resolves to whether they were ordered. */
export const build = (settlementId: string, kindId: string, count: number) => invoke<boolean>("build", { settlementId, kindId, count });

export const getClock = () => invoke<ClockView>("get_clock");
/** `speed` must be one of `ClockView.speeds`; the sim ignores anything else. */
export const setSpeed = (speed: number) => invoke<ClockView>("set_speed", { speed });
export const togglePause = () => invoke<ClockView>("toggle_pause");
/** Called with the new clock after every batch of ticks. Resolves to the function that stops listening. */
export const onClock = (handler: (clock: ClockView) => void): Promise<UnlistenFn> =>
  listen<ClockView>("clock", (event) => handler(event.payload));
