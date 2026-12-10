import { invoke, isTauri } from "@tauri-apps/api/core";
import type { MapView } from "../types";

/** In a plain browser (`make web`), the Vite dev server answers in place of Tauri. */
const devFetch = async <T>(path: string): Promise<T> => {
  const res = await fetch(path);
  if (!res.ok) throw new Error(await res.text());
  return res.json() as Promise<T>;
};

export const getMap = () => (isTauri() ? invoke<MapView>("get_map") : devFetch<MapView>("/__sim/map"));
