import { useCallback, useEffect, useRef, useState } from "react";

/** How long the mouse rests on something before its panel opens, so passing over it doesn't. In milliseconds. */
const OPEN_DELAY = 150;
/** How long the panel stays once the mouse is gone: enough to move over into it. */
const CLOSE_DELAY = 300;

export interface HoverPanelState {
  /** What the panel is open for; null while it is closed. */
  openId: string | null;
  /** Where the panel's top goes, in pixels from the top of the window: level with what it is open for. Null while it is closed. */
  anchorY: number | null;
  /** The mouse came onto the thing with this id, whose top is `anchorY` pixels from the top of the window. */
  enter: (id: string, anchorY?: number) => void;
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

  const [open, setOpen] = useState<{ id: string; anchorY: number | null } | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const isOver = useRef(false);
  const isEditing = useRef(false);

  /** Open the panel for `id` at `anchorY`, or close it, after `delay`, instead of whatever was about to happen. */
  const openLater = useCallback((id: string | null, delay: number, anchorY: number | null = null) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setOpen(id === null ? null : { id, anchorY }), delay);
  }, []);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const enter = useCallback((id: string, anchorY?: number) => {
    isOver.current = true;
    // While the player types, nothing else takes the panel's place.
    if (!isEditing.current) openLater(id, OPEN_DELAY, anchorY ?? null);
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
    setOpen(null);
  }, []);

  return { openId: open?.id ?? null, anchorY: open?.anchorY ?? null, enter, enterPanel, leave, setEditing, close };
};
