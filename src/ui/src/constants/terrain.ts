import type { LandTerrain } from "../types";

// Grayscale placeholders, lightest (open land) to darkest (rough land).
export const TERRAIN_COLOR: Record<LandTerrain, string> = {
  Farmlands: "#fafafa",
  Plains: "#f0f0f0",
  Marsh: "#e6e6e6",
  Hills: "#dcdcdc",
  Forest: "#d2d2d2",
  Mountains: "#c8c8c8",
};
