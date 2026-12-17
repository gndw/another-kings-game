import { useEffect, useState } from "react";
import { getActionLog } from "@/services/sim-service";
import type { ActionLogEntryView } from "@/types";
import { useDay } from "./useDay";

export const useActionLog = (landId: string | null): ActionLogEntryView[] | null => {

  const day = useDay();
  const [log, setLog] = useState<{ landId: string; entries: ActionLogEntryView[] } | null>(null);

  useEffect(() => {
    if (!landId) return;
    let live = true;
    getActionLog(landId).then(
      (entries) => {
        if (live) setLog({ landId, entries });
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [landId, day]);

  return log && log.landId === landId ? log.entries : null;
};
