import type { ReactNode } from "react";

interface MapLayoutProps {
  map: ReactNode;
  top?: ReactNode;
  right?: ReactNode;
  /** Details of what is in `right`, shown to its left; its box is as tall as the taller of the two. */
  rightDetail?: ReactNode;
  bottom?: ReactNode;
}

/** Full-screen map with HUD slots floating over it. */
const MapLayout = ({ map, top, right, rightDetail, bottom }: MapLayoutProps) => {

  return (
    <div className="relative h-full">
      <div className="h-full">{map}</div>
      {top && <div className="pointer-events-none absolute top-[18px] left-1/2 -translate-x-1/2">{top}</div>}
      {right && (
        <div className="absolute top-5 right-5 flex">
          {rightDetail}
          <div className="self-start">{right}</div>
        </div>
      )}
      {bottom && <div className="pointer-events-none absolute bottom-3 left-4">{bottom}</div>}
    </div>
  );
};

export default MapLayout;
