import { useMemo, useRef, useState } from "react";
import { cn } from "cn";
import type { ConvoyView, MapView as MapData } from "@/types";
import { convoyMarks } from "@/utils/convoys";
import {
  bounds, fieldPaths, hillPaths, landBorders, mountainPaths, pinePaths, reedPaths, riverPath, roadPath,
  territoryPath, treePaths, type Box,
} from "@/utils/geometry";
import CartIcon from "../../level-1/CartIcon/CartIcon";
import SettlementIcon from "../../level-1/SettlementIcon/SettlementIcon";
import "./MapView.css";

interface MapViewProps {
  map: MapData;
  /** The carts on the road between towns. */
  convoys: ConvoyView[];
  selectedLandId: string | null;
  onSelectLand: (id: string | null) => void;
}

const MIN_ZOOM_W = 150;
const DRAG_THRESHOLD_PX = 4;

const MapView = ({ map, convoys, selectedLandId, onSelectLand }: MapViewProps) => {
  const svgRef = useRef<SVGSVGElement>(null);
  const home = useMemo(() => bounds(map.lands.flatMap((l) => l.territory), 120), [map]);
  const [view, setView] = useState<Box>(home);
  const [hoveredLandId, setHoveredLandId] = useState<string | null>(null);
  const drag = useRef<{ start: DOMPoint; view: Box; ctm: DOMMatrix; moved: boolean } | null>(null);

  // Land names are not drawn on the map.
  const lands = useMemo(() => map.lands.map((l) => ({ ...l, d: territoryPath(l.territory) })), [map]);

  const borders = useMemo(() => landBorders(map.lands), [map]);

  const rivers = useMemo(() => map.rivers.map((r) => ({ id: r.id, d: riverPath(r.points) })), [map]);

  const mountains = useMemo(() => map.mountains.map((m) => mountainPaths(m.position, m.width, m.height)), [map]);

  const hills = useMemo(() => map.hills.map((h) => hillPaths(h.position, h.width, h.height)), [map]);

  // Every forest's trees together, back to front, so nearer trees overlap those behind.
  const trees = useMemo(
    () =>
      map.forests
        .flatMap((f) => f.trees.map((t) => ({ t, pine: f.kind === "pine" })))
        .sort((a, b) => a.t[1] - b.t[1] || a.t[0] - b.t[0])
        .map(({ t: [x, y, size], pine }) => (pine ? pinePaths : treePaths)([x, y], size)),
    [map],
  );

  // Flat marks, each kind as a single path: they never need to overlap in order.
  const reeds = useMemo(() => reedPaths(map.marshes.flatMap((m) => m.reeds)), [map]);
  const fields = useMemo(() => fieldPaths(map.fields.flatMap((f) => f.plots)), [map]);

  // Everything but the land, for drawing sea routes: a frame round the map with the land cut out.
  const water = useMemo(() => {
    const { x, y, w, h } = home;
    return `M${x - w * 2},${y - h * 2}h${w * 5}v${h * 5}h${-w * 5}Z` + lands.map((l) => l.d).join("");
  }, [home, lands]);

  const roads = useMemo(() => map.roads.map((r) => ({ id: r.id, d: roadPath(r.points) })), [map]);

  const carts = useMemo(() => convoyMarks(convoys, map.roads), [convoys, map]);

  /** Screen (client) coordinates → map coordinates, using a given CTM. */
  const toMap = (x: number, y: number, ctm: DOMMatrix) =>
    new DOMPoint(x, y).matrixTransform(ctm.inverse());

  const onWheel = (e: React.WheelEvent) => {
    const ctm = svgRef.current?.getScreenCTM();
    if (!ctm) return;
    const p = toMap(e.clientX, e.clientY, ctm);
    const factor = Math.exp(e.deltaY * 0.0015);
    setView((v) => {
      const w = Math.min(Math.max(v.w * factor, MIN_ZOOM_W), home.w * 3);
      const k = w / v.w;
      // keep the point under the cursor fixed
      return { x: p.x - (p.x - v.x) * k, y: p.y - (p.y - v.y) * k, w, h: v.h * k };
    });
  };

  const onPointerDown = (e: React.PointerEvent) => {
    const ctm = svgRef.current?.getScreenCTM();
    if (!ctm || e.button !== 0) return;
    drag.current = { start: new DOMPoint(e.clientX, e.clientY), view, ctm, moved: false };
  };

  const onPointerMove = (e: React.PointerEvent) => {
    const d = drag.current;
    if (!d) return;
    if (!d.moved && Math.hypot(e.clientX - d.start.x, e.clientY - d.start.y) < DRAG_THRESHOLD_PX) return;
    if (!d.moved) {
      d.moved = true;
      svgRef.current?.setPointerCapture(e.pointerId);
    }
    const a = toMap(d.start.x, d.start.y, d.ctm);
    const b = toMap(e.clientX, e.clientY, d.ctm);
    setView({ ...d.view, x: d.view.x - (b.x - a.x), y: d.view.y - (b.y - a.y) });
  };

  const onPointerUp = (e: React.PointerEvent) => {
    const d = drag.current;
    drag.current = null;
    if (d?.moved) return; // was a pan, not a click
    const landId = (e.target as Element).closest("[data-land-id]")?.getAttribute("data-land-id");
    onSelectLand(landId ?? null);
  };

  // Settlement names and markers keep their on-screen size when zooming in (so they shrink
  // against the map and leave the land visible), and scale with the map when zoomed out.
  const markScale = Math.min(1, view.w / home.w);
  // The hover and selection outlines likewise keep a thin on-screen width when zoomed in.
  const HOVER_WIDTH = 1.5;
  const SELECTED_WIDTH = 2;

  const hovered = hoveredLandId ? lands.find((l) => l.id === hoveredLandId) : null;
  const selected = selectedLandId ? lands.find((l) => l.id === selectedLandId) : null;

  return (
    <svg
      ref={svgRef}
      className="map-view"
      viewBox={`${view.x} ${view.y} ${view.w} ${view.h}`}
      onWheel={onWheel}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onDoubleClick={() => setView(home)}
    >
      <defs>
        <radialGradient id="sea" cx="50%" cy="50%" r="75%">
          <stop offset="0%" style={{ stopColor: "var(--map-sea-inner)" }} />
          <stop offset="100%" style={{ stopColor: "var(--map-sea-outer)" }} />
        </radialGradient>
        <filter id="paper" x="0" y="0" width="100%" height="100%">
          <feTurbulence type="fractalNoise" baseFrequency="0.035" numOctaves={3} seed={7} />
          <feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 0.18 0" />
          <feComposite in2="SourceGraphic" operator="in" />
          <feBlend in="SourceGraphic" mode="multiply" />
        </filter>
        {/* the land, to cut rivers off at the coast */}
        <clipPath id="land">
          {lands.map((l) => <path key={l.id} d={l.d} clipRule="evenodd" />)}
        </clipPath>
        {/* the water: everything but the land (lakes, as holes in the land, count as water) */}
        <clipPath id="water">
          <path d={water} clipRule="evenodd" />
        </clipPath>
      </defs>

      <rect x={home.x - home.w * 2} y={home.y - home.h * 2} width={home.w * 5} height={home.h * 5} fill="url(#sea)" />

      {/* shallow water: thick strokes under the land read as a coastline halo */}
      <g className="map-view-coast">
        {lands.map((l) => <path key={l.id} d={l.d} className="map-view-coast-outer" />)}
        {lands.map((l) => <path key={l.id} d={l.d} className="map-view-coast-inner" />)}
      </g>

      <g filter="url(#paper)">
        {lands.map((l) => (
          <path
            key={l.id}
            d={l.d}
            data-land-id={l.id}
            className="map-view-land"
            fillRule="evenodd"
            onPointerEnter={() => setHoveredLandId(l.id)}
            onPointerLeave={() => setHoveredLandId((h) => (h === l.id ? null : h))}
          />
        ))}
      </g>

      {/* flat marks on the land: field plots and marsh reeds, under rivers and roads */}
      <g className="map-view-marks">
        <path d={fields.fields} className="map-view-field" />
        <path d={fields.furrows} className="map-view-field-furrow" />
        <path d={reeds.water} className="map-view-marsh-water" />
        <path d={reeds.blades} className="map-view-reed" />
      </g>

      {/* rivers: filled outlines, thin at the source and wide at the mouth, under borders and roads;
          clipped to the land so each one ends at the coast */}
      <g className="map-view-rivers" clipPath="url(#land)">
        {rivers.map((r) => <path key={r.id} d={r.d} className="map-view-river" />)}
      </g>

      {/* borders: the coast and between kingdoms, none inside a kingdom so its lands read as one */}
      <path d={borders} className="map-view-border" />

      {/* roads: faint dashed lines along their routed path, under outlines, names and settlements */}
      <g className="map-view-roads">
        <g clipPath="url(#land)">
          {roads.map((r) => <path key={r.id} d={r.d} className="map-view-road" />)}
        </g>
        {/* the same roads where they cross water: sea routes, in blue */}
        <g clipPath="url(#water)">
          {roads.map((r) => <path key={r.id} d={r.d} className="map-view-road-sea" />)}
        </g>
      </g>

      {/* hills: low humps, back to front, behind the trees */}
      <g className="map-view-mountains">
        {hills.map((h, i) => (
          <g key={i}>
            <path d={h.base} className="map-view-hill" />
            <path d={h.shade} className="map-view-mountain-shade" />
            <path d={h.outline} className="map-view-mountain-line" />
          </g>
        ))}
      </g>

      {/* forests: one small tree per entry (round or pine), back to front, under the mountains */}
      <g className="map-view-trees">
        {trees.map((t, i) => (
          <g key={i}>
            <path d={t.trunk} className="map-view-tree-trunk" />
            <path d={t.crown} className="map-view-tree" />
            <path d={t.shade} className="map-view-tree-shade" />
          </g>
        ))}
      </g>

      {/* mountains: shaded triangles, back to front, over roads and under names and settlements */}
      <g className="map-view-mountains">
        {mountains.map((m, i) => (
          <g key={i}>
            <path d={m.base} className="map-view-mountain" />
            <path d={m.shade} className="map-view-mountain-shade" />
            <path d={m.outline} className="map-view-mountain-line" />
          </g>
        ))}
      </g>

      {hovered && hovered !== selected && (
        <path d={hovered.d} className="map-view-land-hover" strokeWidth={HOVER_WIDTH * markScale} />
      )}
      {selected && <path d={selected.d} className="map-view-land-selected" strokeWidth={SELECTED_WIDTH * markScale} />}


      {/* carts on the road: filled when loaded, empty on the way back */}
      <g>
        {carts.map((c) => (
          <g key={c.key} transform={`translate(${c.x} ${c.y}) scale(${c.isWestward ? -markScale : markScale} ${markScale})`}>
            <CartIcon isLoaded={c.isLoaded} />
          </g>
        ))}
      </g>

      {/* other settlements: a small dot; the name shows while the dot or its land is hovered */}
      <g>
        {map.settlements.filter((s) => !s.isCapital).map((s) => (
          <g
            key={s.id}
            data-land-id={s.landId}
            className={cn("map-view-settlement-minor", hoveredLandId === s.landId && "map-view-settlement-minor-shown")}
            transform={`translate(${s.position[0]} ${s.position[1]}) scale(${markScale})`}
          >
            <circle r={10} className="map-view-settlement-hit" />
            <circle r={4} className="map-view-settlement-dot" />
            <text y={19} className="map-view-settlement-label">{s.name}</text>
          </g>
        ))}
      </g>

      {/* capitals: the full marker with the name always shown */}
      <g>
        {map.settlements.filter((s) => s.isCapital).map((s) => (
          <g
            key={s.id}
            data-land-id={s.landId}
            className="map-view-settlement"
            transform={`translate(${s.position[0]} ${s.position[1]}) scale(${markScale})`}
          >
            <SettlementIcon />
            <text y={30} className="map-view-settlement-label">{s.name}</text>
          </g>
        ))}
      </g>
    </svg>
  );
};

export default MapView;
