interface MapTitleProps {
  title: string;
}

const MapTitle = ({ title }: MapTitleProps) => {

  return (
    <header className="font-heading text-lg font-semibold tracking-[0.25em] whitespace-nowrap text-foreground uppercase [text-shadow:0_2px_6px_rgba(0,0,0,0.6)]">
      {title}
    </header>
  );
};

export default MapTitle;
