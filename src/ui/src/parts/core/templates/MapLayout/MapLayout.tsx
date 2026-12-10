import type { ReactNode } from "react";

interface MapLayoutProps {
  map: ReactNode;
  top?: ReactNode;
  right?: ReactNode;
  bottom?: ReactNode;
}

/** Full-screen map with HUD slots floating over it. */
const MapLayout = ({ map, top, right, bottom }: MapLayoutProps) => {

  return (
    <div className="relative h-full">
      <div className="h-full">{map}</div>
      {top && <div className="pointer-events-none absolute top-[18px] left-1/2 -translate-x-1/2">{top}</div>}
      {right && <div className="absolute top-5 right-5">{right}</div>}
      {bottom && <div className="pointer-events-none absolute bottom-3 left-4">{bottom}</div>}
    </div>
  );
};

export default MapLayout;
