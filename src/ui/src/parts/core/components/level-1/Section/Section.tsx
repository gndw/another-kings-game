import type { ReactNode } from "react";

interface SectionProps {
  title: string;
  /** Shown at the right end of the title. */
  aside?: ReactNode;
  children: ReactNode;
}

/** A titled part of a panel or page, under a thin line. */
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
