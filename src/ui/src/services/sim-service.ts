import { invoke } from "@tauri-apps/api/core";
import type { MapView } from "../types";

export const getMap = () => invoke<MapView>("get_map");
