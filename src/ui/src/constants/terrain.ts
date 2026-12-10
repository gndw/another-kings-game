import type { LandTerrain } from "../types";

// Soft, desaturated fills, so the land reads by terrain without overpowering the map.
export const TERRAIN_COLOR: Record<LandTerrain, string> = {
  Farmlands: "#efe9cf",
  Plains: "#e3ead0",
  Marsh: "#d5e0d6",
  Hills: "#e3dccb",
  Forest: "#cddcc6",
  Mountains: "#d6d3cf",
};
