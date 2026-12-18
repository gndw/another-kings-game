import type { MoneyView, RuleKind, RuleOutcomeView, RuleView, TownRefView, TownRulesView, TradeShortfall } from "@/types";

export const RULE_KINDS: { kind: RuleKind; label: string }[] = [
  { kind: "reserve", label: "Reserve" },
  { kind: "supplyTown", label: "Supply a town" },
  { kind: "supplyKingdom", label: "Supply the kingdom's towns" },
  { kind: "sellToPartners", label: "Sell to partner kingdoms" },
  { kind: "export", label: "Export through a port" },
];

export const newRule = (kind: RuleKind, towns: TownRefView[]): RuleView | null => {
  switch (kind) {
    case "reserve":
      return { kind, days: 30, import: true };
    case "supplyTown":
      return towns[0] ? { kind, town: towns[0].id } : null;
    default:
      return { kind };
  }
};

export const ruleTitle = (rule: RuleView, towns: TownRefView[]): string => {
  switch (rule.kind) {
    case "reserve":
      return `Reserve ${rule.days} days`;
    case "supplyTown":
      return `Supply ${towns.find((t) => t.id === rule.town)?.name ?? rule.town}`;
    case "supplyKingdom":
      return "Supply the kingdom's towns";
    case "sellToPartners":
      return "Sell to partner kingdoms";
    case "export":
      return "Export through the nearest port";
  }
};

export const ruleDescription = (rule: RuleView): string => {
  switch (rule.kind) {
    case "reserve":
      return "Keeps that many days of what households and buildings use, and for a seasonal good what lasts until the next harvest.";
    case "supplyTown":
      return "Gives what is left to that town when its reserve is short.";
    case "supplyKingdom":
      return "Gives what is left to the kingdom's towns whose reserves are short, nearest first.";
    case "sellToPartners":
      return "Sells what is left at its full price to towns of kingdoms with a pact whose reserves are short.";
    case "export":
      return "Sends what is left to the nearest port, where merchant ships buy it below its price.";
  }
};

export const shortText = (short: TradeShortfall): string => {
  switch (short) {
    case "none":
      return "";
    case "noTradingHall":
      return "no working Trading Hall";
    case "importOff":
      return "short, and doesn't import";
    case "noSource":
      return "short: no town can spare it and no port is in reach";
    case "cantPay":
      return "short: the treasury can't pay for more";
    case "noSurplus":
      return "nothing left to give";
    case "nobodyShort":
      return "no town is short of it";
    case "noPort":
      return "no port within reach";
    case "portFull":
      return "the port's hold is full";
  }
};

export const isProblem = (short: TradeShortfall): boolean => !["none", "noSurplus", "nobodyShort"].includes(short);

export interface RuleSummary {
  wanted: number;
  met: number;
  ordered: number;
  incoming: number;
  moved: number;
  money: MoneyView | null;
  problems: string[];
  notes: string[];
}

const addMoney = (a: MoneyView | null, b: MoneyView | null): MoneyView | null => (a && b ? { ...a, amount: a.amount + b.amount } : (a ?? b));

export const summarize = (towns: TownRulesView[], index: number): RuleSummary => {
  const summary: RuleSummary = { wanted: 0, met: 0, ordered: 0, incoming: 0, moved: 0, money: null, problems: [], notes: [] };
  for (const town of towns) {
    const o: RuleOutcomeView | undefined = town.outcomes[index];
    if (!o) continue;
    summary.wanted += o.wanted;
    summary.met += o.met;
    summary.ordered += o.ordered;
    summary.incoming += o.incoming;
    summary.moved += o.moved;
    summary.money = addMoney(summary.money, o.money);
    const text = towns.length > 1 ? `${town.name}: ${shortText(o.short)}` : shortText(o.short);
    if (isProblem(o.short)) summary.problems.push(text);
    else if (o.short !== "none") summary.notes.push(text);
  }
  return summary;
};

export const coverDays = (held: number, needADay: number): number | null => (needADay > 0 ? Math.floor(held / needADay) : null);
