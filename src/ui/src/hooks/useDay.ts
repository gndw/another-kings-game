import { useEffect, useState } from "react";
import { getClock, onClock } from "@/services/sim-service";
import type { ClockView } from "@/types";

const dayKey = (c: ClockView) => `${c.year}-${c.month}-${c.day}`;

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
