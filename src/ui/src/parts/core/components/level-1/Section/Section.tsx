import type { ReactNode } from "react";

interface SectionProps {
  title: string;
  aside?: ReactNode;
  children: ReactNode;
}

const Section = ({ title, aside, children }: SectionProps) => {

  return (
    <section className="border-t pt-2">
      <div className="mb-1.5 flex items-baseline justify-between gap-3">
        <h3 className="font-heading text-[10px] tracking-[0.2em] text-muted-foreground uppercase">{title}</h3>
        {aside && <span className="text-[10px] text-muted-foreground tabular-nums">{aside}</span>}
      </div>
      {children}
    </section>
  );
};

export default Section;
