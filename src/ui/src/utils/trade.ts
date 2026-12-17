import type { AgreementView, WagonView } from "@/types";
import { formatNumber } from "./format";

export const isStarting = (a: AgreementView): boolean => a.daysAway !== null && a.days <= 2 * a.daysAway + 1 && a.deliveredADay === 0;

export const isBehind = (a: AgreementView): boolean => a.shortfall !== "none";

export const shortfallText = (a: AgreementView): string => {
  switch (a.shortfall) {
    case "sourceShort":
      return `${a.from.name} can't spare it above its own reserve`;
    case "noWagons":
      return "no wagon free to carry it";
    case "noRoad":
      return "no road between the towns";
    case "unpaid":
      return `${a.to.name}'s kingdom couldn't pay for the last load`;
    case "portFull":
      return `the port at ${a.to.name} is full`;
    case "none":
      if (a.once) return a.once.delivered > 0 || a.inTransit > 0 ? "on its way" : "first load on its way";
      return isStarting(a) ? "first load on its way" : "on track";
  }
};

export const wagonPlace = (w: WagonView): string => {
  if (w.place === "home" || !w.town) return `at ${w.home.name}`;
  const day = `day ${formatNumber(w.day)} of ${formatNumber(w.days)}`;
  return w.place === "out" ? `to ${w.town.name}, ${day}` : `back from ${w.town.name}, ${day}`;
};

export const wagonFilled = (w: WagonView): number | null =>
  w.legs.length === 0 ? null : w.legs.reduce((sum, l) => sum + l.loaded, 0) / (w.legs.length * w.capacity);

export const agreementTitle = (a: AgreementView, settlementId: string): { good: string; how: string; town: string } => {
  if (a.export) {
    return a.from.id === settlementId ? { good: a.resource.name, how: "exported through", town: `${a.to.name}'s port` } : { good: a.resource.name, how: "exported by", town: a.from.name };
  }
  return a.to.id === settlementId ? { good: a.resource.name, how: "from", town: a.from.name } : { good: a.resource.name, how: "to", town: a.to.name };
};

export const agreementsOf = (agreements: AgreementView[], settlementId: string): AgreementView[] =>
  agreements.filter((a) => a.from.id === settlementId || a.to.id === settlementId);
