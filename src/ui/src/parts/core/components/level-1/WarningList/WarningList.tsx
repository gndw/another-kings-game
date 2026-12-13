import { TriangleAlertIcon } from "lucide-react";

interface WarningListProps {
  warnings: string[];
}

/** What is wrong, one line each; nothing at all when all is well. */
const WarningList = ({ warnings }: WarningListProps) => {

  if (warnings.length === 0) return null;

  return (
    <ul className="flex flex-col gap-1 rounded-sm bg-muted px-2 py-1.5 font-semibold tabular-nums">
      {warnings.map((w) => (
        <li key={w} className="flex items-start gap-1.5">
          <TriangleAlertIcon className="mt-0.5 size-3 shrink-0" />
          {w}
        </li>
      ))}
    </ul>
  );
};

export default WarningList;
