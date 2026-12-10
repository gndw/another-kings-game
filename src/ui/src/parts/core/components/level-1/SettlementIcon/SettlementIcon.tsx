import "./SettlementIcon.css";

// Cluster of houses, drawn in a 24x24 box centred on the origin.
const GLYPH = "M-9,8V0L-5,-4L-1,0V8ZM-1,8V-3L4,-8L9,-3V8ZM2,8V3H6V8Z";

/** SVG group (not an <svg>), so it can be placed on the map or inside a standalone <svg>. */
const SettlementIcon = () => {

  return (
    <g className="settlement-icon">
      <circle r={14} className="settlement-icon-badge" />
      <path d={GLYPH} className="settlement-icon-glyph" transform="scale(0.85)" />
    </g>
  );
};

export default SettlementIcon;
