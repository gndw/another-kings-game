interface PageTitleProps {
  title: string;
  subtitle?: string;
}

const PageTitle = ({ title, subtitle }: PageTitleProps) => {

  return (
    <header className="flex items-baseline gap-3">
      <h1 className="font-heading text-lg font-semibold tracking-[0.25em] text-foreground uppercase">{title}</h1>
      {subtitle && <span className="text-xs text-muted-foreground">{subtitle}</span>}
    </header>
  );
};

export default PageTitle;
