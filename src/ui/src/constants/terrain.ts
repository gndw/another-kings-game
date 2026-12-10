import type { LandTerrain } from "../types";

// Grayscale placeholders, lightest (open land) to darkest (rough land).
export const TERRAIN_COLOR: Record<LandTerrain, string> = {
  Farmlands: "#c8c8c8",
  Plains: "#bababa",
  Marsh: "#a9a9a9",
  Hills: "#9a9a9a",
  Forest: "#8a8a8a",
  Mountains: "#7a7a7a",
};
