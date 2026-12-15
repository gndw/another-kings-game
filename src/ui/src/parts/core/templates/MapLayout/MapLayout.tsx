import { useLayoutEffect, useRef, useState, type ReactNode } from "react";

/** How far floating panels keep from the edges of the map, in pixels (Tailwind's `5`). */
const EDGE = 20;

interface MapLayoutProps {
  map: ReactNode;
  top?: ReactNode;
  right?: ReactNode;
  /** Details of what is in `right`, shown to its left. */
  rightDetail?: ReactNode;
  /** Where the top of `rightDetail` goes, in pixels from the top of the window; it moves up only as far as it must to fit. Null puts it level with `right`. */
  rightDetailTop?: number | null;
  bottom?: ReactNode;
}

/** Full-screen map with HUD slots floating over it. */
const MapLayout = ({ map, top, right, rightDetail, rightDetailTop = null, bottom }: MapLayoutProps) => {

  const rootRef = useRef<HTMLDivElement>(null);
  const rightRef = useRef<HTMLDivElement>(null);
  const detailRef = useRef<HTMLDivElement>(null);
  const [detailOffset, setDetailOffset] = useState(0);

  // Before it is painted, put the detail at the asked height, measured from the top of `right`,
  // kept inside the map at the bottom and at the top. Its height changes with its content, so this runs on every render.
  useLayoutEffect(() => {
    const root = rootRef.current?.getBoundingClientRect();
    const box = rightRef.current?.getBoundingClientRect();
    const height = detailRef.current?.offsetHeight ?? 0;
    if (!root || !box) return;
    const wanted = rightDetailTop ?? box.top;
    const fitted = Math.max(root.top + EDGE, Math.min(wanted, root.bottom - EDGE - height));
    setDetailOffset(Math.round(fitted - box.top));
  });

  return (
    <div ref={rootRef} className="relative h-full">
      <div className="h-full">{map}</div>
      {top && <div className="pointer-events-none absolute top-[18px] left-1/2 -translate-x-1/2">{top}</div>}
      {right && (
        <div ref={rightRef} className="absolute top-5 right-5">
          {rightDetail && (
            <div ref={detailRef} className="absolute right-full" style={{ top: detailOffset }}>
              {rightDetail}
            </div>
          )}
          {right}
        </div>
      )}
      {bottom && <div className="pointer-events-none absolute bottom-3 left-4">{bottom}</div>}
    </div>
  );
};

export default MapLayout;
