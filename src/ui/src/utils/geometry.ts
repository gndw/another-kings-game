import type { Point, Polygon, RiverPoint } from "../types";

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
    const [c1, c2, p2] = curveControls(pts, i);
    d += `C${c1[0]},${c1[1]} ${c2[0]},${c2[1]} ${p2[0]},${p2[1]}`;
  }
  return d;
}

/** How finely `roadPoint` measures each piece of a road. */
const ROAD_STEPS = 12;

/** The point `share` (0 to 1) of the way along the curve of `roadPath`, and the direction the road runs there (length 1). */
export function roadPoint(pts: Point[], share: number): { point: Point; direction: Point } {
  // The curve as short straight lines.
  const line: Point[] = [pts[0]];
  for (let i = 0; i < pts.length - 1; i++) {
    const p1 = pts[i], [c1, c2, p2] = curveControls(pts, i);
    for (let s = 1; s <= ROAD_STEPS; s++) {
      const t = s / ROAD_STEPS, u = 1 - t;
      const at = (k: 0 | 1) => u * u * u * p1[k] + 3 * u * u * t * c1[k] + 3 * u * t * t * c2[k] + t * t * t * p2[k];
      line.push([at(0), at(1)]);
    }
  }
  // Walk along them until that share of their length is behind.
  const lengths = line.slice(1).map((p, i) => Math.hypot(p[0] - line[i][0], p[1] - line[i][1]));
  let left = share * lengths.reduce((a, b) => a + b, 0);
  let i = 0;
  while (i < lengths.length - 1 && left > lengths[i]) left -= lengths[i++];
  const [a, b] = [line[i], line[i + 1]], length = lengths[i] || 1;
  const direction: Point = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
  return { point: [a[0] + direction[0] * left, a[1] + direction[1] * left], direction };
}

/** Bézier controls (c1, c2) and end point of the Catmull-Rom segment from `pts[i]` to `pts[i + 1]`. */
function curveControls(pts: Point[], i: number): [Point, Point, Point] {
  const p0 = pts[Math.max(0, i - 1)], p1 = pts[i], p2 = pts[i + 1], p3 = pts[Math.min(pts.length - 1, i + 2)];
  const c1: Point = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
  const c2: Point = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
  return [c1, c2, p2];
}

/**
 * SVG path data for a mountain drawn as a triangle: `outline` is its two slopes (open at the
 * foot), `shade` the darker right-hand face and `base` the whole triangle, for its fill. The
 * point is the middle of its foot.
 */
export function mountainPaths([x, y]: Point, width: number, height: number) {
  const left = x - width / 2, right = x + width / 2, top = y - height;
  return {
    outline: `M${left},${y}L${x},${top}L${right},${y}`,
    shade: `M${x},${top}L${right},${y}L${x + width * 0.08},${y}Z`,
    base: `M${left},${y}L${x},${top}L${right},${y}Z`,
  };
}

/**
 * SVG path data for a tree with a round crown: `trunk`, `crown` (the whole circle) and `shade`
 * (its darker right half). The point is the foot of the trunk; `size` the full height.
 */
export function treePaths([x, y]: Point, size: number) {
  const r = size * 0.38, cy = y - size + r;
  return {
    trunk: `M${x},${y}V${cy}`,
    crown: `M${x - r},${cy}a${r},${r} 0 1 0 ${2 * r},0a${r},${r} 0 1 0 ${-2 * r},0`,
    shade: `M${x},${cy - r}A${r},${r} 0 0 1 ${x},${cy + r}Z`,
  };
}

/** A pine: a pointed crown on a short trunk; the same parts as `treePaths`. */
export function pinePaths([x, y]: Point, size: number) {
  const foot = y - size * 0.18, half = size * 0.3, top = y - size;
  return {
    trunk: `M${x},${y}V${foot}`,
    crown: `M${x - half},${foot}L${x},${top}L${x + half},${foot}Z`,
    shade: `M${x},${top}L${x + half},${foot}L${x},${foot}Z`,
  };
}

/** A hill: a low rounded hump, with the same parts as `mountainPaths`. */
export function hillPaths([x, y]: Point, width: number, height: number) {
  const left = x - width / 2, right = x + width / 2, top = y - height;
  // A quadratic curve through the top at its middle; its control point sits twice as high.
  return {
    outline: `M${left},${y}Q${x},${y - 2 * height} ${right},${y}`,
    shade: `M${x},${top}Q${x + width / 4},${top} ${right},${y}L${x + width * 0.1},${y}Z`,
    base: `M${left},${y}Q${x},${y - 2 * height} ${right},${y}Z`,
  };
}

/** Every reed tuft as one path (three blades from a foot), and the water dashes beneath them. */
export function reedPaths(reeds: [number, number, number][]) {
  let blades = "", water = "";
  for (const [x, y, s] of reeds) {
    blades += `M${x - s * 0.35},${y - s * 0.75}L${x},${y}L${x},${y - s}M${x},${y}L${x + s * 0.35},${y - s * 0.75}`;
    water += `M${x - s * 0.7},${y + 1.2}h${s * 0.6}M${x + s * 0.2},${y + 1.2}h${s * 0.5}`;
  }
  return { blades, water };
}

/** Every field plot as one path of tilted rectangles, and one of the furrows across them. */
export function fieldPaths(plots: [number, number, number, number, number][]) {
  let fields = "", furrows = "";
  for (const [x, y, w, h, angle] of plots) {
    const a = (angle * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a);
    const at = (u: number, v: number) => `${(x + u * c - v * s).toFixed(1)},${(y + u * s + v * c).toFixed(1)}`;
    fields += `M${at(-w / 2, -h / 2)}L${at(w / 2, -h / 2)}L${at(w / 2, h / 2)}L${at(-w / 2, h / 2)}Z`;
    for (const v of [-h / 6, h / 6]) furrows += `M${at(-w / 2 + 1, v)}L${at(w / 2 - 1, v)}`;
  }
  return { fields, furrows };
}

const RIVER_STEPS = 10;

/**
 * SVG path data for a river, as a filled outline: the same smooth curve as a road, through
 * every point, but with the width given at each point (changing linearly in between).
 */
export function riverPath(river: RiverPoint[]): string {
  if (river.length < 2) return "";
  const pts = river.map(([x, y]): Point => [x, y]);

  // Sample the centre line, with the width at each sample.
  const line: { p: Point; w: number }[] = [{ p: pts[0], w: river[0][2] }];
  for (let i = 0; i < pts.length - 1; i++) {
    const p1 = pts[i], [c1, c2, p2] = curveControls(pts, i);
    for (let s = 1; s <= RIVER_STEPS; s++) {
      const t = s / RIVER_STEPS, u = 1 - t;
      const a = u * u * u, b = 3 * u * u * t, c = 3 * u * t * t, e = t * t * t;
      line.push({
        p: [a * p1[0] + b * c1[0] + c * c2[0] + e * p2[0], a * p1[1] + b * c1[1] + c * c2[1] + e * p2[1]],
        w: river[i][2] + (river[i + 1][2] - river[i][2]) * t,
      });
    }
  }

  // Offset each sample by half its width either side, across the direction of flow.
  const left: Point[] = [], right: Point[] = [];
  line.forEach(({ p, w }, i) => {
    const a = line[Math.max(0, i - 1)].p, b = line[Math.min(line.length - 1, i + 1)].p;
    const dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy) || 1;
    const nx = (-dy / len) * (w / 2), ny = (dx / len) * (w / 2);
    left.push([p[0] + nx, p[1] + ny]);
    right.push([p[0] - nx, p[1] - ny]);
  });
  const f = (n: number) => +n.toFixed(2);
  return "M" + [...left, ...right.reverse()].map(([x, y]) => `${f(x)},${f(y)}`).join("L") + "Z";
}

/**
 * The borders to draw, as SVG path data: the coast (an edge only one land has) and every edge
 * between lands of different holders. Neighbouring lands repeat the exact same border points,
 * so an edge listed by two lands is a shared border; it is left out when both lands belong to
 * the same kingdom, so the kingdom reads as one. Unclaimed lands each count as their own holder.
 */
export function landBorders(lands: { id: string; territory: Polygon[]; kingdom: { id: string } | null }[]) {
  const key = (a: Point, b: Point) => {
    const p = `${a[0]},${a[1]}`, q = `${b[0]},${b[1]}`;
    return p < q ? `${p}|${q}` : `${q}|${p}`;
  };
  const rings = lands.map((l) => l.territory.flatMap((p) => [p.outer, ...(p.holes ?? [])]));

  const owners = new Map<string, number[]>();
  rings.forEach((rs, i) => rs.forEach((r) => r.forEach((a, j) => {
    const k = key(a, r[(j + 1) % r.length]);
    const o = owners.get(k);
    if (o) { if (!o.includes(i)) o.push(i); } else owners.set(k, [i]);
  })));

  const drawn = (i: number, k: string) => {
    const other = owners.get(k)!.find((x) => x !== i);
    if (other === undefined) return true; // coast
    if (other < i) return false; // drawn already, from the other land
    const a = lands[i].kingdom?.id, b = lands[other].kingdom?.id;
    return a === undefined || a !== b;
  };

  // Join consecutive drawn edges into one run, so dashes flow along it.
  let d = "";
  rings.forEach((rs, i) => rs.forEach((r) => {
    let inRun = false;
    r.forEach((a, j) => {
      const b = r[(j + 1) % r.length];
      const draw = drawn(i, key(a, b));
      if (draw && !inRun) d += `M${a[0]},${a[1]}`;
      if (draw) d += `L${b[0]},${b[1]}`;
      inRun = draw;
    });
  }));
  return d;
}
