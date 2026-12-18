import type { FlowKind, WagonView } from "@/types";
import { formatNumber } from "./format";

export const wagonPlace = (w: WagonView): string => {
  if (w.place === "home" || !w.town) return `at ${w.home.name}`;
  const day = `day ${formatNumber(w.day)} of ${formatNumber(w.days)}`;
  return w.place === "out" ? `to ${w.town.name}, ${day}` : `back from ${w.town.name}, ${day}`;
};

export const wagonFilled = (w: WagonView): number | null =>
  w.legs.length === 0 ? null : w.legs.reduce((sum, l) => sum + l.loaded, 0) / (w.legs.length * w.capacity);

export const FLOW_LABELS: Record<FlowKind, string> = {
  supply: "supplied",
  sale: "sold",
  export: "exported",
  overseas: "bought overseas",
};
