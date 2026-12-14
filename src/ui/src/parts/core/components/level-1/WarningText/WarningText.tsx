import { TriangleAlertIcon } from "lucide-react";
import type { ReactNode } from "react";

interface WarningTextProps {
  children: ReactNode;
}

/** One line to notice, in yellow. */
const WarningText = ({ children }: WarningTextProps) => {

  return (
    <p className="flex items-start gap-1.5 font-semibold text-warning-text tabular-nums">
      <TriangleAlertIcon className="mt-0.5 size-3 shrink-0 fill-warning" />
      <span>{children}</span>
    </p>
  );
};

export default WarningText;
