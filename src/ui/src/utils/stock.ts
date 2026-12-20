import type { StockKeep, StockPlan, TradeLinkRef, TradeLinkView, TradeShortfall } from "@/types";
import { formatNumber } from "./format";

export type LinkSide = "import" | "export";

export const linkRef = (link: TradeLinkView): TradeLinkRef => ({ kind: link.kind, town: link.town.id });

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

export const isProblem = (short: TradeShortfall): boolean => !["none", "noSurplus", "notShort"].includes(short);

export const coverDays = (held: number, needADay: number): number | null => (needADay > 0 ? Math.floor(held / needADay) : null);
