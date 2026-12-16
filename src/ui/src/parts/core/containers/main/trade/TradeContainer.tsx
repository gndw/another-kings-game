import { useState } from "react";
import { useDay } from "@/hooks/useDay";
import { useLoad } from "@/hooks/useLoad";
import { endAgreement, getSettlements, getTrade, makeAgreement, setAgreementRate } from "@/services/sim-service";
import type { ResourceRefView } from "@/types";
import { formatDays, formatNumber } from "@/utils/format";
import { townDemands, townSurplus } from "@/utils/settlement";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import Section from "../../../components/level-1/Section/Section";
import AgreementForm from "../../../components/level-2/AgreementForm/AgreementForm";
import AgreementTable from "../../../components/level-2/AgreementTable/AgreementTable";
import WagonTable from "../../../components/level-2/WagonTable/WagonTable";
import LoadStatusContainer from "../../LoadStatusContainer";

/** The most a day an agreement can be set to. */
const MAX_RATE = 100000;

/** Trade between towns: make agreements, follow how they go, and see where every wagon is. */
const TradeContainer = () => {

  // Wagons move every day; agreements change when the player changes them, also while paused.
  const day = useDay();
  const [changes, setChanges] = useState(0);
  const { data: trade, error } = useLoad(getTrade, `${day}/${changes}`);
  const { data: settlements } = useLoad(getSettlements, `${day}/${changes}`);

  if (!trade || !settlements) {
    return <LoadStatusContainer what="trade" error={error} />;
  }

  const reloadAfter = (change: Promise<unknown>) => {
    change.then(() => setChanges((n) => n + 1));
  };

  // Every town, and every good any town uses or makes, for the form.
  const towns = settlements.map((s) => ({ id: s.id, name: s.name })).sort((a, b) => a.name.localeCompare(b.name));
  const resources = new Map<string, ResourceRefView>();
  for (const s of settlements) for (const g of s.supply) resources.set(g.id, { id: g.id, name: g.name });

  // What the receiving town lacks and the sending one has to spare, with the agreements they already have.
  const gap = (fromId: string, toId: string, resourceId: string) => {
    const from = settlements.find((s) => s.id === fromId);
    const to = settlements.find((s) => s.id === toId);
    return {
      from,
      to,
      short: (to && townDemands(to).find((d) => d.id === resourceId)?.amount) ?? 0,
      spare: (from && townSurplus(from).find((d) => d.id === resourceId)?.amount) ?? 0,
      daysAway: from?.daysTo[toId] ?? null,
    };
  };
  const hint = (fromId: string, toId: string, resourceId: string) => {
    const { from, to, short, spare, daysAway } = gap(fromId, toId, resourceId);
    if (!from || !to) return null;
    const name = resources.get(resourceId)?.name.toLowerCase() ?? "it";
    const lacks = short > 0 ? `${to.name} is short ${formatNumber(short)} ${name} a day` : `${to.name} has enough ${name}`;
    const has = spare > 0 ? `${from.name} has ${formatNumber(spare)} to spare` : `${from.name} has none to spare`;
    return `${lacks}; ${has}. ${daysAway === null ? "No road leads there." : `${formatDays(daysAway)} away.`}`;
  };
  const suggestRate = (fromId: string, toId: string, resourceId: string) => {
    const { short, spare } = gap(fromId, toId, resourceId);
    return short > 0 && spare > 0 ? Math.min(short, spare) : 100;
  };

  const out = trade.wagons.filter((w) => w.place !== "home").length;
  const subtitle = `${trade.agreements.length} agreement${trade.agreements.length === 1 ? "" : "s"} · ${trade.wagons.length} wagons, ${out} on the road`;

  return (
    <PageTemplate top={<PageTitle title="Trade" subtitle={subtitle} />}>
      <div className="flex flex-col gap-6">
        <Section title="New agreement">
          <AgreementForm
            towns={towns}
            resources={[...resources.values()]}
            maxRate={MAX_RATE}
            hint={hint}
            suggestRate={suggestRate}
            onAgree={(fromId, toId, resourceId, rate) => reloadAfter(makeAgreement(fromId, toId, resourceId, rate))}
          />
        </Section>
        <Section title="Agreements">
          <AgreementTable
            agreements={trade.agreements}
            maxRate={MAX_RATE}
            onSetRate={(id, rate) => reloadAfter(setAgreementRate(id, rate))}
            onEnd={(id) => reloadAfter(endAgreement(id))}
          />
        </Section>
        <Section title="Wagons">
          <WagonTable wagons={trade.wagons} />
        </Section>
      </div>
    </PageTemplate>
  );
};

export default TradeContainer;
