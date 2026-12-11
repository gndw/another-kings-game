import { useMemo, useRef, useState } from "react";
import { cn } from "cn";
import type { MapView as MapData } from "@/types";
import { bounds, landBorders, mountainPaths, riverPath, roadPath, territoryPath, type Box } from "@/utils/geometry";
import { dotClearance, fitLandLabel } from "@/utils/landLabel";
import SettlementIcon from "../../level-1/SettlementIcon/SettlementIcon";
import "./MapView.css";

interface MapViewProps {
  map: MapData;
  selectedLandId: string | null;
  onSelectLand: (id: string | null) => void;
}

const MIN_ZOOM_W = 150;
const DRAG_THRESHOLD_PX = 4;

const MapView = ({ map, selectedLandId, onSelectLand }: MapViewProps) => {
  const svgRef = useRef<SVGSVGElement>(null);
  const home = useMemo(() => bounds(map.lands.flatMap((l) => l.territory), 120), [map]);
  const [view, setView] = useState<Box>(home);
  const [hoveredLandId, setHoveredLandId] = useState<string | null>(null);
  const drag = useRef<{ start: DOMPoint; view: Box; ctm: DOMMatrix; moved: boolean } | null>(null);

  const lands = useMemo(
    () =>
      map.lands.map((l) => {
        // A capital's land shares its name, which the capital marker already shows. Other lands
        // keep their name, placed so it stays clear of their settlement's dot.
        const hasCapital = map.settlements.some((s) => s.landId === l.id && s.isCapital);
        const dots = map.settlements.filter((s) => s.landId === l.id).map((s) => dotClearance(s.position));
        const label = hasCapital ? null : fitLandLabel(l.name, l.territory, dots);
        return { ...l, d: territoryPath(l.territory), label };
      }),
    [map],
  );

  const borders = useMemo(() => landBorders(map.lands), [map]);

  const rivers = useMemo(() => map.rivers.map((r) => ({ id: r.id, d: riverPath(r.points) })), [map]);

  const mountains = useMemo(() => map.mountains.map((m) => mountainPaths(m.position, m.width, m.height)), [map]);

  const roads = useMemo(() => map.roads.map((r) => ({ id: r.id, d: roadPath(r.points) })), [map]);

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

      {/* rivers: filled outlines, thin at the source and wide at the mouth, under borders and roads;
          clipped to the land so each one ends at the coast */}
      <g className="map-view-rivers" clipPath="url(#land)">
        {rivers.map((r) => <path key={r.id} d={r.d} className="map-view-river" />)}
      </g>

      {/* borders: the coast and between kingdoms, none inside a kingdom so its lands read as one */}
      <path d={borders} className="map-view-border" />

      {/* roads: faint dashed lines along their routed path, under outlines, names and settlements */}
      <g className="map-view-roads">
        {roads.map((r) => <path key={r.id} d={r.d} className="map-view-road" />)}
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

      {hovered && hovered !== selected && <path d={hovered.d} className="map-view-land-hover" />}
      {selected && <path d={selected.d} className="map-view-land-selected" />}

      {/* land names: overlaid on the land, sized and tilted to stay inside it */}
      <g className="map-view-land-labels">
        {lands.map(({ id, name, label }) => label && (
          <text
            key={id}
            className="map-view-land-label"
            transform={`translate(${label.x} ${label.y}) rotate(${label.angle})`}
            y={label.fontSize * 0.36}
            fontSize={label.fontSize}
            textLength={label.length}
            lengthAdjust="spacing"
          >
            {name}
          </text>
        ))}
      </g>

      {/* other settlements: a small dot; the name shows while the dot or its land is hovered */}
      <g>
        {map.settlements.filter((s) => !s.isCapital).map((s) => (
          <g
            key={s.id}
            data-land-id={s.landId}
            className={cn("map-view-settlement-minor", hoveredLandId === s.landId && "map-view-settlement-minor-shown")}
            transform={`translate(${s.position[0]} ${s.position[1]})`}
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
            transform={`translate(${s.position[0]} ${s.position[1]})`}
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
