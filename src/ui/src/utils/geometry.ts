import type { Point, Polygon } from "../types";

const ring = (pts: Point[]) => "M" + pts.map(([x, y]) => `${x},${y}`).join("L") + "Z";

/** SVG path data for a multipolygon; use with fill-rule="evenodd" so holes cut out. */
export const territoryPath = (polys: Polygon[]) =>
  polys.map((p) => ring(p.outer) + (p.holes ?? []).map(ring).join("")).join("");

export interface Box { x: number; y: number; w: number; h: number }

export function bounds(polys: Polygon[], pad: number): Box {
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const p of polys) for (const [x, y] of p.outer) {
    minX = Math.min(minX, x); minY = Math.min(minY, y);
    maxX = Math.max(maxX, x); maxY = Math.max(maxY, y);
  }
  return { x: minX - pad, y: minY - pad, w: maxX - minX + 2 * pad, h: maxY - minY + 2 * pad };
}
