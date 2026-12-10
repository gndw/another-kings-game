import type { Point, Polygon } from "../types";

/** Where and how big to draw a land's name so it stays inside the land. */
export interface LandLabel {
  x: number;
  y: number;
  /** Rotation in degrees (SVG, clockwise). */
  angle: number;
  fontSize: number;
  /** Text width in map units; pass as `textLength` so the glyphs fill exactly this. */
  length: number;
}

const ADVANCE = 0.6; // JetBrains Mono advance width, in em
const SPACING = 0.2; // letter spacing, in em
const CAP = 0.72; // cap height, in em (the name is drawn uppercase)
const MAX_FONT = 34;
const MIN_FONT = 7;
const MAX_TILT = 30; // degrees either way
const TILT_STEP = 5;
const LINES = 64; // scanlines across the land per angle
const FILL = 0.86; // share of the free run the text may take, leaving a margin at the ends
const BAND = 0.8; // share of the free band height the cap height may take

type Interval = [number, number];

/** Inside intervals of the rings along the horizontal line at `v` (even-odd, so holes cut out). */
const scan = (rings: Point[][], v: number): Interval[] => {
  const xs: number[] = [];
  for (const r of rings) {
    for (let i = 0, j = r.length - 1; i < r.length; j = i++) {
      const [u0, v0] = r[j], [u1, v1] = r[i];
      if (v0 > v !== v1 > v) xs.push(u0 + ((v - v0) * (u1 - u0)) / (v1 - v0));
    }
  }
  xs.sort((a, b) => a - b);
  const out: Interval[] = [];
  for (let i = 0; i + 1 < xs.length; i += 2) out.push([xs[i], xs[i + 1]]);
  return out;
};

const intersect = (a: Interval[], b: Interval[]): Interval[] => {
  const out: Interval[] = [];
  for (let i = 0, j = 0; i < a.length && j < b.length; ) {
    const lo = Math.max(a[i][0], b[j][0]), hi = Math.min(a[i][1], b[j][1]);
    if (lo < hi) out.push([lo, hi]);
    if (a[i][1] < b[j][1]) i++; else j++;
  }
  return out;
};

const subtract = (a: Interval[], [lo, hi]: Interval): Interval[] =>
  a.flatMap(([s, e]): Interval[] => {
    if (hi <= s || lo >= e) return [[s, e]];
    const out: Interval[] = [];
    if (lo > s) out.push([s, lo]);
    if (hi < e) out.push([hi, e]);
    return out;
  });

/**
 * Fit `name` inside the land: the largest font whose text box (rotated by at most ±30°)
 * lies wholly inside one of the land's polygons and clear of `obstacles` (rings in map
 * units, e.g. the box around a settlement and its name). Returns null if it can't fit.
 */
export function fitLandLabel(name: string, polys: Polygon[], obstacles: Point[][] = []): LandLabel | null {
  const n = name.length;
  if (n === 0) return null;
  const widthEm = n * ADVANCE + (n - 1) * SPACING;

  let best: (LandLabel & { score: number }) | null = null;

  for (const poly of polys) {
    const rings = [poly.outer, ...(poly.holes ?? [])];

    for (let deg = -MAX_TILT; deg <= MAX_TILT; deg += TILT_STEP) {
      const a = (deg * Math.PI) / 180, cos = Math.cos(a), sin = Math.sin(a);
      // u runs along the text, v across it.
      const toUV = ([x, y]: Point): Point => [x * cos + y * sin, -x * sin + y * cos];
      const local = rings.map((r) => r.map(toUV));
      const blocks = obstacles.map((r) => r.map(toUV));

      let vMin = Infinity, vMax = -Infinity;
      for (const [, v] of local[0]) { vMin = Math.min(vMin, v); vMax = Math.max(vMax, v); }
      const step = (vMax - vMin) / LINES;

      const vs: number[] = [];
      const runs: Interval[][] = [];
      for (let k = 1; k < LINES; k++) {
        const v = vMin + k * step;
        let iv = scan(local, v);
        for (const b of blocks) for (const cut of scan([b], v)) iv = subtract(iv, cut);
        vs.push(v);
        runs.push(iv);
      }

      // Grow a band of consecutive scanlines; the text must fit the run they all share.
      for (let i = 0; i < runs.length; i++) {
        let shared = runs[i];
        for (let j = i + 1; j < runs.length && shared.length > 0; j++) {
          shared = intersect(shared, runs[j]);
          const run = shared.reduce<Interval | null>((m, r) => (!m || r[1] - r[0] > m[1] - m[0] ? r : m), null);
          if (!run) break;
          const height = vs[j] - vs[i];
          const fontSize = Math.min(MAX_FONT, (height * BAND) / CAP, ((run[1] - run[0]) * FILL) / widthEm);
          // Prefer flatter text: a tilt has to buy a clearly larger font to win.
          const score = fontSize * (1 - Math.abs(deg) / 200);
          if (fontSize >= MIN_FONT && (!best || score > best.score)) {
            const u = (run[0] + run[1]) / 2, v = (vs[i] + vs[j]) / 2;
            best = {
              x: u * cos - v * sin,
              y: u * sin + v * cos,
              angle: deg,
              fontSize,
              length: widthEm * fontSize,
              score,
            };
          }
        }
      }
    }
  }

  if (!best) return null;
  const { score: _, ...label } = best;
  return label;
}

/** Map-unit box around a settlement's icon and the name drawn under it, for `fitLandLabel`. */
export const settlementBox = ([x, y]: Point, name: string): Point[] => {
  const half = Math.max(18, (name.length * 7.2) / 2 + 6);
  return [[x - half, y - 18], [x + half, y - 18], [x + half, y + 38], [x - half, y + 38]];
};
