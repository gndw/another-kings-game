interface MapTitleProps {
  title: string;
}

const MapTitle = ({ title }: MapTitleProps) => {

  return (
    <header className="font-heading text-lg font-semibold tracking-[0.25em] whitespace-nowrap text-foreground uppercase [text-shadow:0_1px_4px_rgba(255,255,255,0.8)]">
      {title}
    </header>
  );
};

export default MapTitle;
