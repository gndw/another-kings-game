import { useState } from "react";
import { useDay } from "@/hooks/useDay";
import { useLoad } from "@/hooks/useLoad";
import { endAgreement, getSettlements, getTrade, makeAgreement, setAgreementRate } from "@/services/sim-service";
import type { ResourceRefView } from "@/types";
import { draftAgreement } from "@/utils/agreement";
import { formatDays, formatNumber } from "@/utils/format";
import PageTemplate from "../../../templates/PageTemplate/PageTemplate";
import PageTitle from "../../../components/level-1/PageTitle/PageTitle";
import Section from "../../../components/level-1/Section/Section";
import AgreementContract from "../../../components/level-2/AgreementContract/AgreementContract";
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
  // The agreement being drawn up on a contract, if any; its numbers follow the days while it is open.
  const [drafting, setDrafting] = useState<{ fromId: string; toId: string; resourceId: string } | null>(null);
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
  const hint = (fromId: string, toId: string, resourceId: string) => {
    const draft = draftAgreement(fromId, toId, resourceId, settlements, trade);
    if (!draft) return null;
    const { from, to, short, spare, daysAway } = draft;
    const name = draft.resource.name.toLowerCase();
    const lacks = short > 0 ? `${to.name} is short ${formatNumber(short)} ${name} a day` : `${to.name} has enough ${name}`;
    const has = spare > 0 ? `${from.name} has ${formatNumber(spare)} to spare` : `${from.name} has none to spare`;
    return `${lacks}; ${has}. ${daysAway === null ? "No road leads there." : `${formatDays(daysAway)} away.`}`;
  };
  const draft = drafting && draftAgreement(drafting.fromId, drafting.toId, drafting.resourceId, settlements, trade);

  const out = trade.wagons.filter((w) => w.place !== "home").length;
  const subtitle = `${trade.agreements.length} agreement${trade.agreements.length === 1 ? "" : "s"} · ${trade.wagons.length} wagons, ${out} on the road`;

  return (
    <PageTemplate top={<PageTitle title="Trade" subtitle={subtitle} />}>
      <div className="flex flex-col gap-6">
        <Section title="New agreement">
          <AgreementForm
            towns={towns}
            resources={[...resources.values()]}
            hint={hint}
            onDraft={(fromId, toId, resourceId) => setDrafting({ fromId, toId, resourceId })}
          />
          <AgreementContract
            draft={draft}
            maxRate={MAX_RATE}
            onAgree={(amount, once) => {
              if (drafting) reloadAfter(makeAgreement(drafting.fromId, drafting.toId, drafting.resourceId, amount, once));
              setDrafting(null);
            }}
            onEnd={(agreementId) => {
              reloadAfter(endAgreement(agreementId));
              setDrafting(null);
            }}
            onCancel={() => setDrafting(null)}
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
