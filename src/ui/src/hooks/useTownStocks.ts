import { useEffect, useState } from "react";
import { getTownStocks } from "@/services/sim-service";
import type { TownStockView } from "@/types";
import { useDay } from "./useDay";

export const useTownStocks = (settlementId: string | null, days: number, changes: number): TownStockView[] | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<TownStockView[] | null>(null);

  useEffect(() => {
    if (!settlementId) return;
    let live = true;
    getTownStocks(settlementId, days).then(
      (views) => {
        if (live) setLoaded(views);
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [settlementId, days, changes, day]);

  return loaded && loaded.length > 0 && loaded[0].id === settlementId ? loaded : null;
};
