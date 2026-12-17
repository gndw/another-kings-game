import { useEffect } from "react";
import { useClock } from "@/hooks/useClock";
import TimeControls from "../components/level-2/TimeControls/TimeControls";

const isTyping = (target: EventTarget | null) =>
  target instanceof HTMLElement && (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName));

const TopBarContainer = () => {

  const { clock, selectSpeed, togglePause } = useClock();
  const speeds = clock?.speeds;

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey || isTyping(e.target)) return;
      if (e.code === "Space") {
        e.preventDefault();
        if (!e.repeat) togglePause();
        return;
      }
      const index = Number(e.key) - 1;
      if (speeds && Number.isInteger(index) && index >= 0 && index < speeds.length) {
        selectSpeed(speeds[index]);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [speeds, selectSpeed, togglePause]);

  if (!clock) return null;

  return <TimeControls clock={clock} onSelectSpeed={selectSpeed} onTogglePause={togglePause} />;
};

export default TopBarContainer;
