import { useEffect, useState } from "react";
import { getResourceRules } from "@/services/sim-service";
import type { ResourceRulesView } from "@/types";
import { useDay } from "./useDay";

export const useResourceRules = (kingdomId: string, resourceId: string, days: number, changes: number): ResourceRulesView | null => {

  const day = useDay();
  const [loaded, setLoaded] = useState<ResourceRulesView | null>(null);

  useEffect(() => {
    let live = true;
    getResourceRules(kingdomId, resourceId, days).then(
      (view) => {
        if (live) setLoaded(view);
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [kingdomId, resourceId, days, changes, day]);

  return loaded;
};
