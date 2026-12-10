import { invoke } from "@tauri-apps/api/core";
import type { KingdomRowView, LandRowView, MapView, SettlementRowView } from "../types";

export const getMap = () => invoke<MapView>("get_map");
export const getLands = () => invoke<LandRowView[]>("get_lands");
export const getSettlements = () => invoke<SettlementRowView[]>("get_settlements");
export const getKingdoms = () => invoke<KingdomRowView[]>("get_kingdoms");
