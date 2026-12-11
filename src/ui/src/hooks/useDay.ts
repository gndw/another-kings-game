import { useEffect, useState } from "react";
import { getClock, onClock } from "@/services/sim-service";
import type { ClockView } from "@/types";

const dayKey = (c: ClockView) => `${c.year}-${c.month}-${c.day}`;

/**
 * The current game day as a key (`"1100-2-14"`), changing as days pass. It changes at most once
 * per clock event (once a second while running), however many days that covered. Pass it to
 * `useLoad` as `refreshKey` to reload data that changes as buildings work (stockpiles, building
 * statuses).
 */
export const useDay = (): string => {

  const [day, setDay] = useState("");

  useEffect(() => {
    let stopped = false;
    const unlisten = onClock((c) => {
      if (!stopped) setDay(dayKey(c));
    });
    getClock().then((c) => {
      if (!stopped) setDay(dayKey(c));
    });
    return () => {
      stopped = true;
      unlisten.then((stop) => stop());
    };
  }, []);

  return day;
};
