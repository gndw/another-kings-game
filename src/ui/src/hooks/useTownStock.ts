import { useEffect, useState } from "react";
import { getTownStock } from "@/services/sim-service";
import type { TownStockView } from "@/types";
import { useDay } from "./useDay";

export const useTownStock = (settlementId: string | null, resourceId: string, days: number, changes: number): TownStockView | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<TownStockView | null>(null);

  useEffect(() => {
    if (!settlementId) return;
    let live = true;
    getTownStock(settlementId, resourceId, days).then(
      (view) => {
        if (live) setLoaded(view);
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [settlementId, resourceId, days, changes, day]);

  return loaded && loaded.id === settlementId ? loaded : null;
};
