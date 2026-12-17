import type { MoneyView, ResourceRefView, SettlementRowView, TradeView } from "@/types";
import { townDemands, townSurplus } from "./settlement";

export interface AgreementParty {
  id: string;
  name: string;
  kingdom: string | null;
  holds: number;
  wagons: { count: number; free: number; capacity: number };
}

export interface AgreementDraft {
  from: AgreementParty;
  to: AgreementParty;
  resource: ResourceRefView;
  export: { buysAt: number; shipsADay: number; otherExports: number } | null;
  short: number;
  spare: number;
  daysAway: number | null;
  unitPrice: MoneyView | null;
  buyerTreasury: MoneyView | null;
  current: { id: string; rate: number; once: { amount: number; delivered: number } | null } | null;
  suggested: number;
}

export const draftAgreement = (fromId: string, toId: string, resourceId: string, settlements: SettlementRowView[], trade: TradeView | null, isExport = false, shipmentId?: string): AgreementDraft | null => {
  const from = settlements.find((s) => s.id === fromId);
  const to = settlements.find((s) => s.id === toId);
  const resource = settlements.flatMap((s) => s.supply).find((g) => g.id === resourceId);
  const port = to?.buildings.find((b) => b.port)?.port ?? null;
  if (!from || !to || !resource || (isExport ? !port : from.id === to.id)) return null;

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

  const short = isExport ? 0 : (townDemands(to).find((d) => d.id === resourceId)?.amount ?? 0);
  const spare = townSurplus(from).find((d) => d.id === resourceId)?.amount ?? 0;
  const existing = trade?.agreements.find((a) =>
    shipmentId ? a.id === shipmentId : a.from.id === fromId && a.to.id === toId && a.resource.id === resourceId && a.export === isExport && a.once === null,
  );
  const current = existing ? { id: existing.id, rate: existing.rate, once: existing.once } : null;
  const more = short > 0 && spare > 0 ? Math.min(short, spare) : 0;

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
    suggested: current && !current.once ? current.rate : isExport ? Math.max(1, spare) || 100 : more > 0 ? more : 100,
  };
};
