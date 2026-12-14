import type { ReactNode } from "react";

interface PolicyCardProps {
  title: string;
  /** What it does. */
  description: string;
  /** What sets it, at the right end of the title, if that is all it takes. */
  control?: ReactNode;
  children?: ReactNode;
}

/** One policy the player sets, in a thin border that keeps it apart from the others. */
const PolicyCard = ({ title, description, control, children }: PolicyCardProps) => {

  return (
    <div className="flex flex-col gap-1.5 rounded-sm border p-2">
      <div className="flex items-center justify-between gap-3">
        <h4 className="font-semibold">{title}</h4>
        {control}
      </div>
      <p className="text-muted-foreground">{description}</p>
      {children}
    </div>
  );
};

export default PolicyCard;
