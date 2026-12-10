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

/**
 * SVG path data for a road through `pts`: straight for two points, otherwise a smooth
 * curve through every point (Catmull-Rom, drawn as cubic Béziers).
 */
export function roadPath(pts: Point[]): string {
  if (pts.length < 2) return "";
  let d = `M${pts[0][0]},${pts[0][1]}`;
  for (let i = 0; i < pts.length - 1; i++) {
    const p0 = pts[Math.max(0, i - 1)], p1 = pts[i], p2 = pts[i + 1], p3 = pts[Math.min(pts.length - 1, i + 2)];
    const c1: Point = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
    const c2: Point = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
    d += `C${c1[0]},${c1[1]} ${c2[0]},${c2[1]} ${p2[0]},${p2[1]}`;
  }
  return d;
}
