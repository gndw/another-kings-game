import { useEffect, useState } from "react";
import { getMigration } from "@/services/sim-service";
import type { MigrationView } from "@/types";
import { useDay } from "./useDay";

export const useMigration = (settlementId: string | null, days: number): MigrationView | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<{ settlementId: string; migration: MigrationView | null } | null>(null);

  useEffect(() => {
    if (!settlementId) return;
    let live = true;
    getMigration(settlementId, days).then(
      (migration) => {
        if (live) setLoaded({ settlementId, migration });
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [settlementId, days, day]);

  return loaded && loaded.settlementId === settlementId ? loaded.migration : null;
};
