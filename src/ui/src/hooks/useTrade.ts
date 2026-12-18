import { useEffect, useState } from "react";
import { getTrade } from "@/services/sim-service";
import type { TradeView } from "@/types";
import { useDay } from "./useDay";

export const useTrade = (kingdomId: string, days: number, changes: number): TradeView | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<TradeView | null>(null);

  useEffect(() => {
    let live = true;
    getTrade(kingdomId, days).then(
      (view) => {
        if (live) setLoaded(view);
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [kingdomId, days, changes, day]);

  return loaded;
};
