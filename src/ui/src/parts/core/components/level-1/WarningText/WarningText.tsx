import { TriangleAlertIcon } from "lucide-react";
import type { ReactNode } from "react";

interface WarningTextProps {
  children: ReactNode;
  oneLine?: boolean;
}

const WarningText = ({ children, oneLine = false }: WarningTextProps) => {

  return (
    <p className="flex min-w-0 items-start gap-1.5 font-semibold text-warning-text tabular-nums">
      <TriangleAlertIcon className="mt-0.5 size-3 shrink-0 fill-warning" />
      <span className={oneLine ? "truncate" : ""}>{children}</span>
    </p>
  );
};

export default WarningText;
