import { useCallback, useEffect, useState } from "react";
import { getClock, onClock, setSpeed, togglePause } from "@/services/sim-service";
import type { ClockView } from "@/types";

export interface ClockState {
  /** Null until the first `get_clock` answer arrives. */
  clock: ClockView | null;
  selectSpeed: (speed: number) => void;
  togglePause: () => void;
}

/** The game clock, kept live from the sim's `clock` events, with the controls that change it. */
export const useClock = (): ClockState => {

  const [clock, setClock] = useState<ClockView | null>(null);

  useEffect(() => {
    let stopped = false;
    const unlisten = onClock((c) => {
      if (!stopped) setClock(c);
    });
    getClock().then((c) => {
      if (!stopped) setClock(c);
    });
    return () => {
      stopped = true;
      unlisten.then((stop) => stop());
    };
  }, []);

  const selectSpeed = useCallback((speed: number) => {
    setSpeed(speed).then(setClock);
  }, []);

  const toggle = useCallback(() => {
    togglePause().then(setClock);
  }, []);

  return { clock, selectSpeed, togglePause: toggle };
};
