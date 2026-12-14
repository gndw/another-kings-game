import { useCallback, useEffect, useRef, useState } from "react";

/** How long the mouse rests on something before its panel opens, so passing over it doesn't. In milliseconds. */
const OPEN_DELAY = 150;
/** How long the panel stays once the mouse is gone: enough to move over into it. */
const CLOSE_DELAY = 300;

export interface HoverPanelState {
  /** What the panel is open for; null while it is closed. */
  openId: string | null;
  /** The mouse came onto the thing with this id. */
  enter: (id: string) => void;
  /** The mouse came into the panel. */
  enterPanel: () => void;
  /** The mouse left the thing or the panel. */
  leave: () => void;
  /** Whether the player is typing in the panel, which keeps it open wherever the mouse is. */
  setEditing: (isEditing: boolean) => void;
  /** Close it at once. */
  close: () => void;
}

/** A panel that opens while the mouse rests on something, and stays open while the mouse is in the panel. */
export const useHoverPanel = (): HoverPanelState => {

  const [openId, setOpenId] = useState<string | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const isOver = useRef(false);
  const isEditing = useRef(false);

  /** Open the panel for `id`, or close it, after `delay`, instead of whatever was about to happen. */
  const openLater = useCallback((id: string | null, delay: number) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setOpenId(id), delay);
  }, []);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const enter = useCallback((id: string) => {
    isOver.current = true;
    // While the player types, nothing else takes the panel's place.
    if (!isEditing.current) openLater(id, OPEN_DELAY);
  }, [openLater]);

  const enterPanel = useCallback(() => {
    isOver.current = true;
    window.clearTimeout(timer.current);
  }, []);

  const leave = useCallback(() => {
    isOver.current = false;
    window.clearTimeout(timer.current);
    if (!isEditing.current) openLater(null, CLOSE_DELAY);
  }, [openLater]);

  const setEditing = useCallback((editing: boolean) => {
    isEditing.current = editing;
    if (!editing && !isOver.current) openLater(null, CLOSE_DELAY);
  }, [openLater]);

  const close = useCallback(() => {
    window.clearTimeout(timer.current);
    isOver.current = false;
    isEditing.current = false;
    setOpenId(null);
  }, []);

  return { openId, enter, enterPanel, leave, setEditing, close };
};
