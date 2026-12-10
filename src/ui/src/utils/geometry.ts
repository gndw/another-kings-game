import type { Point, Polygon } from "../types";

const ring = (pts: Point[]) => "M" + pts.map(([x, y]) => `${x},${y}`).join("L") + "Z";

/** SVG path data for a multipolygon; use with fill-rule="evenodd" so holes cut out. */
export const territoryPath = (polys: Polygon[]) =>
  polys.map((p) => ring(p.outer) + (p.holes ?? []).map(ring).join("")).join("");

/** Area-weighted centroid of the largest polygon, for placing a label. */
export function labelPoint(polys: Polygon[]): Point {
  let best: { area: number; c: Point } = { area: -1, c: [0, 0] };
  for (const { outer } of polys) {
    let a = 0, cx = 0, cy = 0;
    for (let i = 0, j = outer.length - 1; i < outer.length; j = i++) {
      const [x0, y0] = outer[j], [x1, y1] = outer[i];
      const f = x0 * y1 - x1 * y0;
      a += f; cx += (x0 + x1) * f; cy += (y0 + y1) * f;
    }
    const area = Math.abs(a / 2);
    if (area > best.area) best = { area, c: [cx / (3 * a), cy / (3 * a)] };
  }
  return best.c;
}

export interface Box { x: number; y: number; w: number; h: number }

export function bounds(polys: Polygon[], pad: number): Box {
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const p of polys) for (const [x, y] of p.outer) {
    minX = Math.min(minX, x); minY = Math.min(minY, y);
    maxX = Math.max(maxX, x); maxY = Math.max(maxY, y);
  }
  return { x: minX - pad, y: minY - pad, w: maxX - minX + 2 * pad, h: maxY - minY + 2 * pad };
}
