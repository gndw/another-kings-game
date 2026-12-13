import { useEffect, useState } from "react";
import { getBuildingStats } from "@/services/sim-service";
import type { BuildingStatsView } from "@/types";
import { useDay } from "./useDay";

/**
 * What each building of a settlement did over the last `days` days, refetched when either changes and as
 * days pass. Null while the first load for a settlement is in flight, and when none is given; after
 * changing `days` the old stats stay until the new ones arrive.
 */
export const useBuildingStats = (settlementId: string | null, days: number): BuildingStatsView[] | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<{ settlementId: string; stats: BuildingStatsView[] } | null>(null);

  useEffect(() => {
    if (!settlementId) return;
    let live = true;
    getBuildingStats(settlementId, days).then(
      (stats) => {
        if (live) setLoaded({ settlementId, stats });
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [settlementId, days, day]);

  return loaded && loaded.settlementId === settlementId ? loaded.stats : null;
};
