import { useCallback, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";

const EDGE = 20;

interface MapLayoutProps {
  map: ReactNode;
  top?: ReactNode;
  right?: ReactNode;
  rightDetail?: ReactNode;
  rightDetailTop?: number | null;
  bottom?: ReactNode;
}

const MapLayout = ({ map, top, right, rightDetail, rightDetailTop = null, bottom }: MapLayoutProps) => {

  const rootRef = useRef<HTMLDivElement>(null);
  const rightRef = useRef<HTMLDivElement>(null);
  const detailRef = useRef<HTMLDivElement>(null);
  const [detailOffset, setDetailOffset] = useState(0);
  const [detailMaxHeight, setDetailMaxHeight] = useState<number | null>(null);

  const hasDetail = Boolean(rightDetail);

  const place = useCallback(() => {
    const root = rootRef.current?.getBoundingClientRect();
    const box = rightRef.current?.getBoundingClientRect();
    if (!root || !box) return;
    const room = Math.round(root.height - 2 * EDGE);
    setDetailMaxHeight(room);
    const height = Math.min(detailRef.current?.offsetHeight ?? 0, room);
    const wanted = rightDetailTop ?? box.top;
    const fitted = Math.max(root.top + EDGE, Math.min(wanted, root.bottom - EDGE - height));
    setDetailOffset(Math.round(fitted - box.top));
  }, [rightDetailTop]);

  useLayoutEffect(place);

  useEffect(() => {
    const watched = [rootRef.current, detailRef.current].filter((e): e is HTMLDivElement => e !== null);
    const observer = new ResizeObserver(place);
    watched.forEach((e) => observer.observe(e));
    return () => observer.disconnect();
  }, [place, hasDetail]);

  return (
    <div ref={rootRef} className="relative h-full">
      <div className="h-full">{map}</div>
      {top && <div className="pointer-events-none absolute top-[18px] left-1/2 -translate-x-1/2">{top}</div>}
      {right && (
        <div ref={rightRef} className="absolute top-5 right-5">
          {rightDetail && (
            <div ref={detailRef} className="absolute right-full flex flex-col" style={{ top: detailOffset, maxHeight: detailMaxHeight ?? undefined }}>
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
