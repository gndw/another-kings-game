import { useCallback, useEffect, useRef, useState } from "react";

const OPEN_DELAY = 150;
const CLOSE_DELAY = 300;

export interface HoverPanelState {
  openId: string | null;
  anchorY: number | null;
  enter: (id: string, anchorY?: number) => void;
  enterPanel: () => void;
  leave: () => void;
  setEditing: (isEditing: boolean) => void;
  close: () => void;
}

export const useHoverPanel = (): HoverPanelState => {

  const [open, setOpen] = useState<{ id: string; anchorY: number | null } | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const isOver = useRef(false);
  const isEditing = useRef(false);

  const openLater = useCallback((id: string | null, delay: number, anchorY: number | null = null) => {
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setOpen(id === null ? null : { id, anchorY }), delay);
  }, []);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const enter = useCallback((id: string, anchorY?: number) => {
    isOver.current = true;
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
