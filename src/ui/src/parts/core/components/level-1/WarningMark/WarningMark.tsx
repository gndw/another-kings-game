import "./WarningMark.css";

interface WarningMarkProps {
  /** What is wrong, shown while hovered. */
  warnings: string[];
}

/** A small warning sign centred on the origin, for the SVG map. */
const WarningMark = ({ warnings }: WarningMarkProps) => {
  return (
    <g className="warning-mark">
      <title>{warnings.join("\n")}</title>
      <path d="M0,-6.5L7,5.5H-7Z" className="warning-mark-sign" />
      <path d="M0,-2.5V1.2M0,3.4V3.5" className="warning-mark-bang" />
    </g>
  );
};

export default WarningMark;
