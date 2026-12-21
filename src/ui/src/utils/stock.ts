import type { AgreementKind, AgreementMode, AgreementState, CartsView, LocalUseRef, StockKeep, StockPlan, TheirStockView, TradeLinkRef, TradeLinkView, TradeShortfall } from "@/types";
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
    case "noCarts":
      return "no carters to carry it yet";
  }
};

export const routeText = (link: TradeLinkView, side: LinkSide): string => {
  const days = link.delivery.roadDays;
  if (link.kind === "town") return days === null ? "no road between the towns" : `carted daily, ${formatDays(days)} on the road`;
  if (side === "import") return days === 0 || days === null ? "landed at our own quay" : `landed at ${link.town.name}, then carted daily, ${formatDays(days)} on the road`;
  return days === 0 || days === null ? "shipped from our own quay" : `carted daily to ${link.town.name}'s quay, ${formatDays(days)} on the road, then shipped`;
};

export const underwayText = (link: TradeLinkView, side: LinkSide): string =>
  side === "export" && link.delivery.atQuay > 0 ? `${formatNumber(link.delivery.atQuay)} at the quay, waiting for a ship` : "";

const theirPlace = (theirs: TheirStockView): string =>
  theirs.block === null ? "their shared stock" : `their ${theirs.block + 1}. ${theirs.keep ? keepTitle(theirs.keep) : "block"}`;

export const theirsText = (theirs: TheirStockView | null, side: LinkSide): string => {
  if (!theirs) return "";
  if (side === "import") return `from ${theirPlace(theirs)} · ${formatNumber(theirs.fill)} there`;
  const full = theirs.size > 0 ? Math.round((theirs.fill / theirs.size) * 100) : 100;
  return `fills ${theirPlace(theirs)} · ${full}% full`;
};

export const cartsText = (kind: AgreementKind, carts: CartsView): string => {
  const total = carts.from + carts.to;
  if (kind === "town" && carts.from > 0 && carts.to > 0) return `${formatNumber(carts.from)} + ${formatNumber(carts.to)} carts`;
  return `${formatNumber(total)} cart${total === 1 ? "" : "s"}`;
};

export const stateText = (state: AgreementState): string => {
  switch (state.kind) {
    case "idle":
      return "idle";
    case "refilling":
      return `refilling, about ${formatDays(state.days)} to target`;
    case "holding":
      return "holding at target";
    case "above":
      return "above target, sending less";
    case "covered":
      return "standing by: the sources above cover it";
    case "selling":
      return "selling its surplus";
  }
};

export const modeText = (mode: AgreementMode, kind: AgreementKind): string =>
  mode.kind === "fixed" ? `fixed ${formatNumber(mode.daily)} a day` : kind === "portSale" ? "auto" : `auto, refills at ${mode.refill / 100}×${mode.hold > 100 ? `, holds ${mode.hold}%` : ""}`;

export const dealText = (link: TradeLinkView): string => {
  if (!link.deal) return "";
  const { state, wanted, carts, carries } = link.deal;
  const kind: AgreementKind = link.kind === "town" ? "town" : "portSale";
  return `${stateText(state)} · aims ${formatNumber(wanted)} a day · ${cartsText(kind, carts)}, carry up to ${formatNumber(carries)}`;
};

export const agreementAim = (mode: AgreementMode, need: number, gap: number, taperDays: number): number => {
  if (mode.kind === "fixed") return mode.daily;
  const wanted = need + Math.floor(gap / taperDays);
  const top = Math.max(Math.floor((need * mode.refill) / 100), Math.floor(Math.max(gap, 0) / taperDays));
  return Math.min(Math.max(wanted, 0), top);
};

export const isProblem = (short: TradeShortfall): boolean => !["none", "noSurplus", "notShort"].includes(short);

export const coverDays = (held: number, needADay: number): number | null => (needADay > 0 ? Math.floor(held / needADay) : null);
