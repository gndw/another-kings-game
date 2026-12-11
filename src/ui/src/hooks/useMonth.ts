import { useEffect, useState } from "react";
import { getClock, onClock } from "@/services/sim-service";
import type { ClockView } from "@/types";

const monthKey = (c: ClockView) => `${c.year}-${c.month}`;

/**
 * The current game month as a key (`"1100-2"`), changing when a new month starts. Pass it to
 * `useLoad` as `refreshKey` to reload data that changes monthly (stockpiles, building statuses).
 */
export const useMonth = (): string => {

  const [month, setMonth] = useState("");

  useEffect(() => {
    let stopped = false;
    const unlisten = onClock((c) => {
      if (!stopped) setMonth(monthKey(c));
    });
    getClock().then((c) => {
      if (!stopped) setMonth(monthKey(c));
    });
    return () => {
      stopped = true;
      unlisten.then((stop) => stop());
    };
  }, []);

  return month;
};
