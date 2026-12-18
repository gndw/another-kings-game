import { useEffect, useState } from "react";
import { getTownTrade } from "@/services/sim-service";
import type { TownTradeView } from "@/types";
import { useDay } from "./useDay";

export const useTownTrade = (settlementId: string | null, days: number, changes: number): TownTradeView | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<TownTradeView | null>(null);

  useEffect(() => {
    if (!settlementId) return;
    let live = true;
    getTownTrade(settlementId, days).then(
      (view) => {
        if (live) setLoaded(view);
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [settlementId, days, changes, day]);

  return loaded && loaded.id === settlementId ? loaded : null;
};
