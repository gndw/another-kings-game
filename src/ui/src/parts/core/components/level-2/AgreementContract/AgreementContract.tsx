import { useState, type ReactNode } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/parts/core/components/ui/dialog";
import type { AgreementDraft, AgreementParty } from "@/utils/agreement";
import { formatDays, formatNumber } from "@/utils/format";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";

interface AgreementContractProps {
  /** The agreement being drawn up; null keeps the contract closed. */
  draft: AgreementDraft | null;
  /** The most a day can be set to. */
  maxRate: number;
  onAgree: (rate: number) => void;
  /** End the agreement the towns already have, by its id. */
  onEnd: (agreementId: string) => void;
  onCancel: () => void;
}

/** Days in a month, for what an agreement comes to over one. */
const MONTH = 30;

/** A sum of money, with 3 decimals below 1 and 2 below 10, such as "0.015", "2.5" or "1,250". */
const formatSum = (amount: number): string => amount.toLocaleString("en-US", { maximumFractionDigits: amount < 1 ? 3 : amount < 10 ? 2 : 0 });

/** A sum of money in its coin, such as "0.25 gold". */
const formatMoney = (amount: number, coin: string): string => `${formatSum(amount)} ${coin.toLowerCase()}`;

/** A numbered clause of the contract. */
const Clause = ({ number, title, children }: { number: string; title: string; children: ReactNode }) => (
  <section className="flex flex-col gap-1.5">
    <h3 className="text-[10px] font-semibold tracking-[0.2em] text-muted-foreground uppercase">
      {number}. {title}
    </h3>
    <div className="flex flex-col gap-1 leading-relaxed">{children}</div>
  </section>
);

/** A line that says something stands in the way of the agreement. */
const Caution = ({ children }: { children: ReactNode }) => <p className="text-warning-text">{children}</p>;

/** One line of the overview: what, and how much. */
const Term = ({ label, children }: { label: string; children: ReactNode }) => (
  <>
    <span className="text-muted-foreground">{label}</span>
    <span className="text-right font-semibold tabular-nums">{children}</span>
  </>
);

/** Where a town signs: a dotted line with its name and kingdom under it. */
const Signature = ({ party, role, name = party.name }: { party: AgreementParty; role: string; name?: string }) => (
  <div className="flex flex-col items-center gap-1">
    <div className="h-6 w-full border-b border-dashed border-foreground/40" />
    <span className="font-semibold">{name}</span>
    <span className="text-[10px] text-muted-foreground">
      {role} · {party.kingdom ?? "unclaimed"}
    </span>
  </div>
);

/** The body of the contract, made again for each draft so the amount starts at what it suggests. */
const Contract = ({ draft, maxRate, onAgree, onEnd, onCancel }: AgreementContractProps & { draft: AgreementDraft }) => {

  const { from, to, resource, short, spare, daysAway, unitPrice, buyerTreasury, current } = draft;
  const exported = draft.export;
  // The port's own town takes its exports to the quay itself.
  const atQuay = exported !== null && daysAway === 0;
  const port = `${to.name}'s port`;
  const [rate, setRate] = useState(Math.min(maxRate, Math.max(1, draft.suggested)));
  const good = resource.name.toLowerCase();
  // What is short and spare is beside what is already agreed, so the picks and the limit add to it.
  const agreed = current?.rate ?? 0;
  const canSpare = agreed + spare;

  // The wagons that must be on the road to carry it: each goes there and back for a load.
  const capacity = Math.max(from.wagons.capacity, to.wagons.capacity);
  const roundTrip = daysAway === null || atQuay ? null : 2 * Math.max(1, daysAway);
  const wagonsNeeded = roundTrip === null || capacity === 0 ? null : Math.ceil((rate * roundTrip) / capacity);
  const wagonsKept = from.wagons.count + to.wagons.count;

  // What the receiving kingdom pays, or the merchants at the port, and how long the buyer's treasury would last at it.
  const costADay = unitPrice ? unitPrice.amount * rate : null;
  const treasuryDays = costADay && buyerTreasury ? Math.floor(buyerTreasury.amount / costADay) : null;

  // Quick picks: as much as the one lacks, or as the other can spare, on top of what is agreed.
  const pick = (label: string, amount: number) =>
    amount > 0 && (
      <Button variant="link" size="xs" className="h-auto p-0 text-xs" onClick={() => setRate(Math.min(maxRate, agreed + amount))}>
        {label} ({formatNumber(agreed + amount)})
      </Button>
    );

  return (
    <div className="bg-card p-1.5 text-xs text-card-foreground shadow-2xl ring-1 ring-foreground/20">
      <div className="flex flex-col gap-5 border border-foreground/25 px-7 py-6">
        {/* The heading: what the paper is and who it binds. */}
        <header className="flex flex-col items-center gap-1 border-b border-foreground/15 pb-4 text-center">
          <span className="text-[10px] tracking-[0.35em] text-muted-foreground uppercase">{exported ? "Charter of Export" : "Charter of Trade"}</span>
          <DialogTitle className="text-lg font-semibold">
            {from.name} <span className="text-muted-foreground">to</span> {exported ? port : to.name}
          </DialogTitle>
          <DialogDescription className="text-xs">
            {exported ? `for the sale of ${good} to merchants from overseas` : `for the carrying of ${good}`}
            {current !== null && `, agreed at ${formatNumber(current.rate)} a day`}
          </DialogDescription>
        </header>

        <Clause number="I" title="The goods">
          <div className="flex flex-wrap items-center gap-2">
            <span>{from.name} sends {exported ? port : to.name}</span>
            <NumberStepper label="A day" value={rate} min={1} max={maxRate} step={10} unit={`${good} a day`} onChange={setRate} />
          </div>
          <p className="text-muted-foreground">
            {current !== null && `Beside what is agreed, `}
            {!exported && <>{to.name} {short > 0 ? `is short ${formatNumber(short)} a day` : "has enough"} and holds {formatNumber(to.holds)};{" "}</>}
            {from.name} {spare > 0 ? `can spare ${formatNumber(spare)} a day` : "has none to spare"} and holds {formatNumber(from.holds)}.
          </p>
          <div className="flex flex-wrap gap-x-4">
            {pick(`What ${to.name} lacks`, short)}
            {pick(`What ${from.name} can spare`, spare)}
          </div>
          {rate > canSpare && (
            <Caution>
              That is more than {from.name} can spare. It only ever gives what it holds above its own reserve, so less may come.
            </Caution>
          )}
          {exported && (
            <p className={rate + exported.otherExports > exported.shipsADay ? "text-warning-text" : "text-muted-foreground"}>
              The port ships up to {formatNumber(exported.shipsADay)} a day
              {exported.otherExports > 0 && `, ${formatNumber(exported.otherExports)} of it agreed by other exports`}. What it can't ship waits in its
              hold, and once that holds a week of shipping, exports wait too.
            </p>
          )}
        </Clause>

        <Clause number="II" title="Carriage">
          {atQuay ? (
            <p>Taken from {from.name}'s own storehouses straight to the quay: no wagons are needed.</p>
          ) : daysAway === null ? (
            <Caution>No road leads between the towns: nothing can be carried.</Caution>
          ) : (
            <>
              <p>
                By ox-wagon, {formatDays(daysAway)} each way. The first load comes in within about {formatDays(roundTrip ?? daysAway)}.
              </p>
              {wagonsNeeded !== null ? (
                <p className="text-muted-foreground">
                  About {formatNumber(wagonsNeeded)} wagon{wagonsNeeded === 1 ? "" : "s"} of {formatNumber(capacity)} must be on the road for it.
                  The two towns keep {formatNumber(wagonsKept)}, {formatNumber(from.wagons.free + to.wagons.free)} at home today.
                </p>
              ) : (
                <Caution>Neither town keeps wagons to carry it.</Caution>
              )}
              {wagonsNeeded !== null && wagonsNeeded > wagonsKept && (
                <Caution>That is more wagons than both towns keep: it will fall behind.</Caution>
              )}
            </>
          )}
        </Clause>

        <Clause number="III" title="Payment">
          {exported ? (
            unitPrice && costADay !== null && from.kingdom !== null ? (
              <p>
                Merchants from overseas pay {Math.round(exported.buysAt * 100)}% of its price, {formatMoney(unitPrice.amount, unitPrice.name)} for
                each {good}, as it ships, into the treasury of {from.kingdom}.
              </p>
            ) : (
              <p className="text-muted-foreground">{from.name} is of no kingdom: what the merchants pay goes to no treasury.</p>
            )
          ) : unitPrice && costADay !== null ? (
            <>
              <p>
                {to.kingdom} pays {from.kingdom} {formatMoney(unitPrice.amount, unitPrice.name)} for each {good}, on delivery.
              </p>
              {buyerTreasury && treasuryDays !== null && (
                <p className={treasuryDays < MONTH ? "text-warning-text" : "text-muted-foreground"}>
                  Its treasury holds {formatMoney(Math.floor(buyerTreasury.amount), buyerTreasury.name)}, enough for{" "}
                  {formatDays(treasuryDays)} of it. Loads it can't pay for are given unpaid.
                </p>
              )}
            </>
          ) : (
            <p className="text-muted-foreground">
              {from.kingdom !== null && from.kingdom === to.kingdom
                ? `Both towns are of ${from.kingdom}: nothing is paid.`
                : "An unclaimed town takes part: nothing is paid."}
            </p>
          )}
        </Clause>

        {/* The overview: the terms in short, a day and a month. */}
        <div className="grid grid-cols-[1fr_auto_auto] gap-x-6 gap-y-1 border border-dashed border-foreground/30 px-4 py-3">
          <span className="text-[10px] tracking-[0.2em] text-muted-foreground uppercase">In short</span>
          <span className="text-right text-[10px] text-muted-foreground">a day</span>
          <span className="text-right text-[10px] text-muted-foreground">a month</span>
          <Term label={resource.name}>{formatNumber(rate)}</Term>
          <span className="text-right font-semibold tabular-nums">{formatNumber(rate * MONTH)}</span>
          {unitPrice && costADay !== null && (
            <>
              <Term label={`${exported ? "Earned" : "Paid"}, ${unitPrice.name.toLowerCase()}`}>{formatSum(costADay)}</Term>
              <span className="text-right font-semibold tabular-nums">{formatSum(costADay * MONTH)}</span>
            </>
          )}
          {wagonsNeeded !== null && (
            <>
              <Term label="Wagons on the road">{formatNumber(wagonsNeeded)}</Term>
              <span />
            </>
          )}
        </div>

        <div className="grid grid-cols-2 gap-8 pt-2">
          <Signature party={from} role="sends" />
          {exported ? <Signature party={to} role="ships" name={port} /> : <Signature party={to} role="receives" />}
        </div>

        <footer className="flex items-center gap-2 border-t border-foreground/15 pt-4">
          {current !== null && (
            <Button variant="ghost" size="sm" onClick={() => onEnd(current.id)}>
              End agreement
            </Button>
          )}
          <span className="flex-1" />
          <Button variant="ghost" size="sm" onClick={onCancel}>
            {current !== null ? "Close" : "Cancel"}
          </Button>
          <Button size="sm" disabled={daysAway === null || rate === current?.rate} onClick={() => onAgree(rate)}>
            {current !== null ? "Agree to the new terms" : "Agree"}
          </Button>
        </footer>
      </div>
    </div>
  );
};

/**
 * A trade agreement drawn up as a paper contract in the middle of the screen: which town sends which good to which,
 * how much a day (to adjust), how it is carried and paid for, an overview a day and a month, and a button to agree.
 */
const AgreementContract = ({ draft, maxRate, onAgree, onEnd, onCancel }: AgreementContractProps) => (
  <Dialog open={draft !== null} onOpenChange={(open) => !open && onCancel()}>
    <DialogContent showCloseButton={false} className="max-w-[calc(100%-2rem)] bg-transparent p-0 ring-0 sm:max-w-xl">
      {draft && (
        <Contract key={`${draft.export ? "export:" : ""}${draft.from.id}>${draft.to.id}:${draft.resource.id}`} draft={draft} maxRate={maxRate} onAgree={onAgree} onEnd={onEnd} onCancel={onCancel} />
      )}
    </DialogContent>
  </Dialog>
);

export default AgreementContract;
