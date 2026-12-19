import type { MoneyView, RuleChoicesView, RuleKind, TownChoiceView, RuleOutcomeView, RuleView, TownRulesView, TradeShortfall } from "@/types";

export const RULE_KINDS: { kind: RuleKind; label: string }[] = [
  { kind: "reserve", label: "Reserve" },
  { kind: "supplyTown", label: "Supply towns" },
  { kind: "sellToTown", label: "Sell to towns" },
  { kind: "export", label: "Export through ports" },
];

const GIVING_CHOICES: Record<Exclude<RuleKind, "reserve">, keyof RuleChoicesView> = {
  supplyTown: "ownTowns",
  sellToTown: "foreignTowns",
  export: "ports",
};

export const newRule = (kind: RuleKind, choices: RuleChoicesView): RuleView | null => {
  if (kind === "reserve") return { kind, days: 30, importFrom: [], buyFrom: [], buyAt: [] };
  const first = choices[GIVING_CHOICES[kind]][0];
  return first ? { kind, towns: [first.id] } : null;
};

export interface TownList {
  label: string;
  empty: string;
  picked: string[];
  choices: TownChoiceView[];
  blocked: string[];
  answered: string | null;
  unanswered: string | null;
  change: (towns: string[]) => RuleView;
}

const named = (rules: RuleView[], pick: (rule: RuleView) => string[] | null): string[] => rules.flatMap((rule) => pick(rule) ?? []);

export const townLists = (rule: RuleView, rules: RuleView[], choices: RuleChoicesView): TownList[] => {
  const imported = named(rules, (r) => (r.kind === "reserve" ? r.importFrom : null));
  const bought = named(rules, (r) => (r.kind === "reserve" ? r.buyFrom : null));
  const supplied = named(rules, (r) => (r.kind === "supplyTown" ? r.towns : null));
  const sold = named(rules, (r) => (r.kind === "sellToTown" ? r.towns : null));
  return listsOf(rule, choices).map((list, i) => ({ ...list, blocked: blockedFor(rule.kind, i, { imported, bought, supplied, sold }), ...answerText(rule.kind, i) }));
};

const answerText = (kind: RuleKind, list: number): { answered: string | null; unanswered: string | null } => {
  switch (kind) {
    case "reserve":
      if (list === 0) return { answered: "supplies it here", unanswered: "doesn't supply it here" };
      if (list === 1) return { answered: "sells it here", unanswered: "doesn't sell it here" };
      return { answered: null, unanswered: null };
    case "supplyTown":
      return { answered: "imports it from here", unanswered: "doesn't import it from here" };
    case "sellToTown":
      return { answered: "buys it from here", unanswered: "doesn't buy it from here" };
    case "export":
      return { answered: null, unanswered: null };
  }
};

const blockedFor = (kind: RuleKind, list: number, named: { imported: string[]; bought: string[]; supplied: string[]; sold: string[] }): string[] => {
  switch (kind) {
    case "reserve":
      return list === 0 ? named.supplied : list === 1 ? named.sold : [];
    case "supplyTown":
      return named.imported;
    case "sellToTown":
      return named.bought;
    case "export":
      return [];
  }
};

const listsOf = (rule: RuleView, choices: RuleChoicesView): Omit<TownList, "blocked" | "answered" | "unanswered">[] => {
  switch (rule.kind) {
    case "reserve":
      return [
        { label: "Import from towns of the kingdom", empty: "Imports from no town of the kingdom.", picked: rule.importFrom, choices: choices.ownTowns, change: (importFrom) => ({ ...rule, importFrom }) },
        { label: "Buy from towns of other kingdoms", empty: "Buys from no town of another kingdom.", picked: rule.buyFrom, choices: choices.foreignTowns, change: (buyFrom) => ({ ...rule, buyFrom }) },
        { label: "Buy overseas at ports", empty: "Buys at no port.", picked: rule.buyAt, choices: choices.ports, change: (buyAt) => ({ ...rule, buyAt }) },
      ];
    case "supplyTown":
      return [{ label: "Towns to supply", empty: "Supplies no town.", picked: rule.towns, choices: choices.ownTowns, change: (towns) => ({ ...rule, towns }) }];
    case "sellToTown":
      return [{ label: "Towns to sell to", empty: "Sells to no town.", picked: rule.towns, choices: choices.foreignTowns, change: (towns) => ({ ...rule, towns }) }];
    case "export":
      return [{ label: "Ports", empty: "Exports through no port.", picked: rule.towns, choices: choices.ports, change: (towns) => ({ ...rule, towns }) }];
  }
};

export const ruleTitle = (rule: RuleView): string => {
  switch (rule.kind) {
    case "reserve":
      return `Reserve ${rule.days} days`;
    case "supplyTown":
      return "Supply towns";
    case "sellToTown":
      return "Sell to towns";
    case "export":
      return "Export through ports";
  }
};

export const ruleDescription = (rule: RuleView): string => {
  switch (rule.kind) {
    case "reserve":
      return "Keeps that many days of what households and buildings use, and for a seasonal good what lasts until the next harvest. When short, it first takes from the kingdom's towns it imports from, then buys from the towns of other kingdoms, top first, if they supply or sell it here. What they can't give is bought overseas at the first port in reach.";
    case "supplyTown":
      return "Gives what is left to these towns of the kingdom, top first, when their reserves are short and they import from here.";
    case "sellToTown":
      return "Sells what is left at its full price to these towns of other kingdoms, top first, when their reserves are short, they import from here and their kingdom has a pact with ours.";
    case "export":
      return "Sends what is left to these ports, top first while each has room, where merchant ships buy it below its price.";
  }
};

export const shortText = (short: TradeShortfall): string => {
  switch (short) {
    case "none":
      return "";
    case "noTradingHall":
      return "no working Trading Hall";
    case "noTowns":
      return "no town picked";
    case "noSource":
      return "short: no listed town can spare it, and no listed port is in reach";
    case "cantPay":
      return "short: the treasury can't pay for more";
    case "noSurplus":
      return "nothing left to give";
    case "nobodyShort":
      return "no listed town is short of it and imports from here";
    case "noPact":
      return "no listed town's kingdom has a pact with ours";
    case "noPort":
      return "no listed port within reach";
    case "portFull":
      return "the port's hold is full";
  }
};

export const isProblem = (short: TradeShortfall): boolean => !["none", "noSurplus", "nobodyShort", "noTowns"].includes(short);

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
