import type { MoneyView, ResourceRefView, SettlementRowView, TradeView } from "@/types";
import { townDemands, townSurplus } from "./settlement";

/** One of the two towns of an agreement being drawn up. */
export interface AgreementParty {
  id: string;
  name: string;
  /** The kingdom holding it; null when unclaimed. */
  kingdom: string | null;
  /** How much of the good its storehouses hold. */
  holds: number;
  /** Its Carters' Yards' wagons: all of them, how many it has carters for and are at home today, and how much one carries. */
  wagons: { count: number; free: number; capacity: number };
}

/** All there is to know to agree that one town sends another a good each day, before the amount is picked. */
export interface AgreementDraft {
  from: AgreementParty;
  to: AgreementParty;
  resource: ResourceRefView;
  /** How much the receiving town is short a day, with its agreements; 0 if it has enough. */
  short: number;
  /** How much the sending town has to spare a day, with its agreements; 0 if none. */
  spare: number;
  /** How many days the quickest way takes; null if no road leads there. */
  daysAway: number | null;
  /** What one costs the receiving kingdom, if the towns are of two kingdoms; null within one. */
  unitPrice: MoneyView | null;
  /** The treasury of the receiving town's kingdom, if it pays and has one. */
  buyerTreasury: MoneyView | null;
  /** The agreement the two towns already have for the good, and how much a day it sends; null if none. */
  current: { id: string; rate: number } | null;
  /** What to start the amount at: as much as the one lacks and the other can spare. */
  suggested: number;
}

/** What to agree on for `from` to send `to` a good, from the settlement rows and the trade view; null if there are no such towns or good. */
export const draftAgreement = (fromId: string, toId: string, resourceId: string, settlements: SettlementRowView[], trade: TradeView | null): AgreementDraft | null => {
  const from = settlements.find((s) => s.id === fromId);
  const to = settlements.find((s) => s.id === toId);
  const resource = settlements.flatMap((s) => s.supply).find((g) => g.id === resourceId);
  if (!from || !to || !resource || from.id === to.id) return null;

  // Each town, with what it holds of the good and its wagons.
  const party = (s: SettlementRowView): AgreementParty => {
    const yards = s.buildings.flatMap((b) => (b.wagons ? [b.wagons] : []));
    return {
      id: s.id,
      name: s.name,
      kingdom: s.kingdom?.name ?? null,
      holds: s.stockpile.goods.find((g) => g.id === resourceId)?.amount ?? 0,
      wagons: {
        count: yards.reduce((n, w) => n + w.count, 0),
        free: yards.reduce((n, w) => n + Math.max(0, w.usable - w.out), 0),
        capacity: Math.max(0, ...yards.map((w) => w.capacity)),
      },
    };
  };

  // What the one lacks and the other can spare, beside what they already agreed.
  const short = townDemands(to).find((d) => d.id === resourceId)?.amount ?? 0;
  const spare = townSurplus(from).find((d) => d.id === resourceId)?.amount ?? 0;
  const existing = trade?.agreements.find((a) => a.from.id === fromId && a.to.id === toId && a.resource.id === resourceId);
  const current = existing ? { id: existing.id, rate: existing.rate } : null;
  const more = short > 0 && spare > 0 ? Math.min(short, spare) : 0;

  // Between two kingdoms the receiving one pays, from its treasury.
  const foreign = from.kingdom !== null && to.kingdom !== null && from.kingdom.id !== to.kingdom.id;
  const unitPrice = foreign ? (trade?.prices.find((p) => p.id === resourceId)?.price ?? null) : null;
  const buyerTreasury = foreign ? (settlements.find((s) => s.kingdom?.id === to.kingdom?.id && s.balance?.treasury)?.balance?.treasury ?? null) : null;

  return {
    from: party(from),
    to: party(to),
    resource: { id: resource.id, name: resource.name },
    short,
    spare,
    daysAway: from.daysTo[toId] ?? null,
    unitPrice,
    buyerTreasury,
    current,
    // An agreement made before starts at its own rate; a new one at what is short and spare.
    suggested: current ? current.rate : more > 0 ? more : 100,
  };
};
