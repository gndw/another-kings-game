import type { LocalUseRef, StockKeep, StockPlan, TheirStockView, TradeLinkRef, TradeLinkView, TradeShortfall } from "@/types";
import { formatDays, formatNumber } from "./format";

export type LinkSide = "import" | "export";

export const linkRef = (link: TradeLinkView): TradeLinkRef => ({ kind: link.kind, town: link.town.id });

export const localUseKey = (local: LocalUseRef): string => (local.kind === "households" ? "households" : `building:${local.building}`);

export const sameUse = (a: LocalUseRef, b: LocalUseRef): boolean => localUseKey(a) === localUseKey(b);

export const moveUse = (plan: StockPlan, local: LocalUseRef, target: string): StockPlan => {
  const without = (list: LocalUseRef[]) => list.filter((u) => !sameUse(u, local));
  const blocks = plan.blocks.map((b, i) => ({ ...b, uses: target === String(i) ? [...without(b.uses), local] : without(b.uses) }));
  return { ...plan, blocks, sharedUses: target === "shared" ? [...without(plan.sharedUses), local] : without(plan.sharedUses) };
};

export const sameLink = (a: TradeLinkRef, b: TradeLinkRef): boolean => a.kind === b.kind && a.town === b.town;

export const keepTitle = (keep: StockKeep): string => (keep.kind === "days" ? `Reserve ${formatNumber(keep.days)} days` : `Dedicated ${formatNumber(keep.amount)}`);

export const importedTowns = (plan: StockPlan): string[] => plan.blocks.flatMap((b) => b.imports.filter((l) => l.kind === "town").map((l) => l.town));

export const exportedTowns = (plan: StockPlan): string[] =>
  [...plan.blocks.flatMap((b) => b.exports), ...plan.shared].filter((l) => l.kind === "town").map((l) => l.town);

export const shortText = (short: TradeShortfall, side: LinkSide, kind: "town" | "port"): string => {
  switch (short) {
    case "none":
      return "";
    case "noTradingHall":
      return "no working Trading Hall";
    case "waiting":
      return side === "import" ? "waiting: that town doesn't export it here yet" : "waiting: that town doesn't import it from here yet";
    case "noPact":
      return "no pact between the kingdoms";
    case "noRoute":
      return kind === "port" ? "port out of reach" : "no road or sea route";
    case "noSurplus":
      return side === "import" ? "that town has none to spare" : "nothing left in this stock";
    case "notShort":
      return "they aren't short of it";
    case "cantPay":
      return "the treasury can't pay for more";
    case "noPort":
      return "no port there";
    case "portFull":
      return "the port's hold is full";
  }
};

export const routeText = (link: TradeLinkView, side: LinkSide): string => {
  const days = link.delivery.roadDays;
  if (link.kind === "town") return days === null ? "no road between the towns" : `by wagon, ${formatDays(days)} on the road`;
  if (side === "import") return days === 0 || days === null ? "landed at our own quay" : `landed at ${link.town.name}, then ${formatDays(days)} by wagon`;
  return days === 0 || days === null ? "shipped from our own quay" : `${formatDays(days)} by wagon to ${link.town.name}'s quay, then by ship`;
};

export const underwayText = (link: TradeLinkView, side: LinkSide): string => {
  const { onRoad, arrivesIn, atQuay } = link.delivery;
  const parts: string[] = [];
  if (atQuay > 0) parts.push(side === "import" ? `${formatNumber(atQuay)} landed, waiting for wagons` : `${formatNumber(atQuay)} at the quay, waiting for a ship`);
  if (onRoad > 0) parts.push(`${formatNumber(onRoad)} on the road${arrivesIn !== null ? `, next ${arrivesIn === 0 ? "today" : `in ${formatDays(arrivesIn)}`}` : ""}`);
  return parts.join(" · ");
};

const theirPlace = (theirs: TheirStockView): string =>
  theirs.block === null ? "their shared stock" : `their ${theirs.block + 1}. ${theirs.keep ? keepTitle(theirs.keep) : "block"}`;

export const theirsText = (theirs: TheirStockView | null, side: LinkSide): string => {
  if (!theirs) return "";
  if (side === "import") return `from ${theirPlace(theirs)} · ${formatNumber(theirs.fill)} there`;
  const full = theirs.size > 0 ? Math.round((theirs.fill / theirs.size) * 100) : 100;
  return `fills ${theirPlace(theirs)} · ${full}% full`;
};

export const isProblem = (short: TradeShortfall): boolean => !["none", "noSurplus", "notShort"].includes(short);

export const coverDays = (held: number, needADay: number): number | null => (needADay > 0 ? Math.floor(held / needADay) : null);
