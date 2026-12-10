import type { SettlementKind } from "@/types";
import "./SettlementIcon.css";

// Glyphs are drawn in a 24x24 box centred on the origin.
const GLYPH: Record<SettlementKind, string> = {
  // crenellated keep
  Castle: "M-8,8V-4H-6V-8H-3V-5H-1V-8H1V-5H3V-8H6V-4H8V8H2V2A2,2 0 0 0 -2,2V8Z",
  // cluster of houses
  City: "M-9,8V0L-5,-4L-1,0V8ZM-1,8V-3L4,-8L9,-3V8ZM2,8V3H6V8Z",
  // spired chapel
  Temple: "M-7,8V-1L0,-6L7,-1V8H2V3A2,2 0 0 0 -2,3V8ZM-1,-6V-10H1V-6Z",
};

interface SettlementIconProps {
  kind: SettlementKind;
}

/** SVG group (not an <svg>), so it can be placed on the map or inside a standalone <svg>. */
const SettlementIcon = ({ kind }: SettlementIconProps) => {

  return (
    <g className="settlement-icon">
      <circle r={14} className="settlement-icon-badge" />
      <path d={GLYPH[kind]} className="settlement-icon-glyph" transform="scale(0.85)" />
    </g>
  );
};

export default SettlementIcon;
