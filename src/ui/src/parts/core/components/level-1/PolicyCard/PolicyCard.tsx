import type { ReactNode } from "react";

interface PolicyCardProps {
  title: string;
  description: string;
  control?: ReactNode;
  children?: ReactNode;
}

const PolicyCard = ({ title, description, control, children }: PolicyCardProps) => {

  return (
    <div className="flex flex-col gap-1.5 rounded-sm border p-2">
      <div className="flex items-center justify-between gap-3">
        <h4 className="font-semibold">{title}</h4>
        {control}
      </div>
      <p className="text-[11px] leading-snug text-muted-foreground">{description}</p>
      {children}
    </div>
  );
};

export default PolicyCard;
