import type { ReactNode } from "react";
import { cn } from "cn";

interface StockSegmentProps {
  title: string;
  detail?: string;
  tone: "block" | "shared" | "others" | "free";
  fill: number;
  children?: ReactNode;
}

const TONES = {
  block: "border-foreground/40 bg-card",
  shared: "border-foreground/25 bg-card",
  others: "border-transparent bg-muted",
  free: "border-dashed border-foreground/20 bg-transparent",
};

const FILLS = {
  block: "bg-foreground/20",
  shared: "bg-foreground/10",
  others: "bg-transparent",
  free: "bg-transparent",
};

const StockSegment = ({ title, detail, tone, fill, children }: StockSegmentProps) => {

  return (
    <div className={cn("relative flex h-full flex-col gap-1 overflow-hidden rounded-sm border p-1.5", TONES[tone])}>
      <div className={cn("absolute inset-x-0 bottom-0", FILLS[tone])} style={{ height: `${Math.min(100, Math.max(0, fill * 100))}%` }} />
      <div className="relative min-w-0">
        <p className="truncate font-semibold">{title}</p>
        {detail && <p className="truncate text-muted-foreground tabular-nums">{detail}</p>}
      </div>
      {children && <div className="relative">{children}</div>}
    </div>
  );
};

export default StockSegment;
