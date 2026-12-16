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
  /** For an export, sold at the port in `to`: the share of the price merchants pay, how much it ships a day, and how much the other exports through it send a day. Null for trade between towns. */
  export: { buysAt: number; shipsADay: number; otherExports: number } | null;
  /** How much the receiving town is short a day, with its agreements; 0 if it has enough. */
  short: number;
  /** How much the sending town has to spare a day, with its agreements; 0 if none. */
  spare: number;
  /** How many days the quickest way takes; null if no road leads there. */
  daysAway: number | null;
  /** What one costs the receiving kingdom, if the towns are of two kingdoms, or what merchants pay for one at the port, for an export; null otherwise. */
  unitPrice: MoneyView | null;
  /** The treasury of the receiving town's kingdom, if it pays and has one. */
  buyerTreasury: MoneyView | null;
  /** The agreement the contract is about, if it exists: the standing one the two towns have for the good, or the one-time shipment opened, with how much of it came. Null if none. */
  current: { id: string; rate: number; once: { amount: number; delivered: number } | null } | null;
  /** What to start the amount at: as much as the one lacks and the other can spare. */
  suggested: number;
}

/**
 * What to agree on for `from` to send `to` a good, from the settlement rows and the trade view, or with `isExport`
 * to export it through the port of `to` (which may be `from` itself); with `shipmentId`, about that one-time shipment.
 * Null if there are no such towns, good or port.
 */
export const draftAgreement = (fromId: string, toId: string, resourceId: string, settlements: SettlementRowView[], trade: TradeView | null, isExport = false, shipmentId?: string): AgreementDraft | null => {
  const from = settlements.find((s) => s.id === fromId);
  const to = settlements.find((s) => s.id === toId);
  const resource = settlements.flatMap((s) => s.supply).find((g) => g.id === resourceId);
  const port = to?.buildings.find((b) => b.port)?.port ?? null;
  if (!from || !to || !resource || (isExport ? !port : from.id === to.id)) return null;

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
  const short = isExport ? 0 : (townDemands(to).find((d) => d.id === resourceId)?.amount ?? 0);
  const spare = townSurplus(from).find((d) => d.id === resourceId)?.amount ?? 0;
  const existing = trade?.agreements.find((a) =>
    shipmentId ? a.id === shipmentId : a.from.id === fromId && a.to.id === toId && a.resource.id === resourceId && a.export === isExport && a.once === null,
  );
  const current = existing ? { id: existing.id, rate: existing.rate, once: existing.once } : null;
  const more = short > 0 && spare > 0 ? Math.min(short, spare) : 0;

  // Between two kingdoms the receiving one pays, from its treasury; at a port, merchants pay a share of the price.
  const foreign = !isExport && from.kingdom !== null && to.kingdom !== null && from.kingdom.id !== to.kingdom.id;
  const price = trade?.prices.find((p) => p.id === resourceId)?.price ?? null;
  const unitPrice = isExport && port && price ? { ...price, amount: price.amount * port.buysAt } : foreign ? price : null;
  const otherExports = (trade?.agreements ?? []).filter((a) => a.export && a.once === null && a.to.id === toId && a.id !== existing?.id).reduce((n, a) => n + a.rate, 0);
  const buyerTreasury = foreign ? (settlements.find((s) => s.kingdom?.id === to.kingdom?.id && s.balance?.treasury)?.balance?.treasury ?? null) : null;

  return {
    from: party(from),
    to: party(to),
    resource: { id: resource.id, name: resource.name },
    export: isExport && port ? { buysAt: port.buysAt, shipsADay: port.shipsADay, otherExports } : null,
    short,
    spare,
    daysAway: from.id === to.id ? 0 : (from.daysTo[toId] ?? null),
    unitPrice,
    buyerTreasury,
    current,
    // An agreement made before starts at its own rate; a new one at what is short and spare.
    suggested: current && !current.once ? current.rate : isExport ? Math.max(1, spare) || 100 : more > 0 ? more : 100,
  };
};
