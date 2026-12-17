import { useEffect, useState } from "react";
import { getBuildingStats } from "@/services/sim-service";
import type { BuildingStatsView } from "@/types";
import { useDay } from "./useDay";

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
