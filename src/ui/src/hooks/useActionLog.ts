import { useEffect, useState } from "react";
import { getActionLog } from "@/services/sim-service";
import type { ActionLogEntryView } from "@/types";
import { useMonth } from "./useMonth";

/**
 * The action log of one land, newest first, refetched when the land changes and when a new month
 * starts (everything logged so far happens on the first of the month). Null while the first load
 * for a land is in flight, and when no land is given.
 */
export const useActionLog = (landId: string | null): ActionLogEntryView[] | null => {

  const month = useMonth();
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
  }, [landId, month]);

  return log && log.landId === landId ? log.entries : null;
};
