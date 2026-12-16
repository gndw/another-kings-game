import { useState, type ReactNode } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/parts/core/components/ui/dialog";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { ResourceRefView, TownRefView } from "@/types";
import type { AgreementDraft, AgreementParty } from "@/utils/agreement";
import { formatDays, formatNumber } from "@/utils/format";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";

interface AgreementContractProps {
  /** The agreement being drawn up; null keeps the contract closed. */
  draft: AgreementDraft | null;
  /** The most a day can be set to; a shipment, a month of it. */
  maxRate: number;
  /** Agree to send `amount` a day, or with `once` just once. */
  onAgree: (amount: number, once: boolean) => void;
  /** End the agreement the contract is about (or cancel the shipment), by its id. */
  onEnd: (agreementId: string) => void;
  onCancel: () => void;
  /** Start on a one-time shipment rather than every day. */
  startOnce?: boolean;
  /** Let the player pick the receiving town and the good on the contract, from these; without it they are fixed. */
  choices?: AgreementChoices;
}

/** What the receiving town and the good can be picked from on the contract. */
export interface AgreementChoices {
  towns: TownRefView[];
  goods: ResourceRefView[];
  onPick: (toId: string, resourceId: string) => void;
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
const Contract = ({ draft, maxRate, onAgree, onEnd, onCancel, startOnce = false, choices }: AgreementContractProps & { draft: AgreementDraft }) => {

  const { from, to, resource, short, spare, daysAway, unitPrice, buyerTreasury, current } = draft;
  const exported = draft.export;
  // A one-time shipment already made can only be followed or cancelled; a standing one can be changed.
  const shipment = current?.once ?? null;
  const [isOnce, setOnce] = useState(shipment !== null || startOnce);
  const [rate, setRate] = useState(Math.min(maxRate, Math.max(1, draft.suggested)));
  const [amount, setAmount] = useState(Math.min(maxRate * MONTH, Math.max(1, shipment?.amount ?? draft.suggested * MONTH)));
  const good = resource.name.toLowerCase();
  // The port's own town takes its exports to the quay itself.
  const atQuay = exported !== null && daysAway === 0;
  const port = `${to.name}'s port`;
  // What is short and spare is beside what is already agreed a day, so the picks and the limit add to it.
  const agreed = !isOnce && current !== null && shipment === null ? current.rate : 0;
  const canSpare = agreed + spare;
  // The agreement this contract is about, if it exists: the standing one, or the shipment.
  const existing = current !== null && (shipment !== null) === isOnce ? current : null;

  // The wagons it needs: each goes there and back for a load. A shipment takes so many loads, a day's rate so many
  // wagons on the road at all times.
  const capacity = Math.max(from.wagons.capacity, to.wagons.capacity);
  const roundTrip = daysAway === null || atQuay ? null : 2 * Math.max(1, daysAway);
  const wagonsKept = from.wagons.count + to.wagons.count;
  const wagonsNeeded = roundTrip === null || capacity === 0 ? null : Math.ceil((rate * roundTrip) / capacity);
  const loads = capacity === 0 ? null : Math.ceil(amount / capacity);
  const shipmentDays = loads === null || roundTrip === null || wagonsKept === 0 ? null : Math.ceil(loads / wagonsKept) * roundTrip;

  // What the receiving kingdom pays, or the merchants at the port: a day, or for the whole shipment.
  const sent = isOnce ? amount : rate;
  const cost = unitPrice ? unitPrice.amount * sent : null;
  const treasuryDays = !isOnce && cost && buyerTreasury ? Math.floor(buyerTreasury.amount / cost) : null;

  // Quick picks for how much.
  const pick = (label: string, value: number, set: (n: number) => void, max: number) =>
    value > 0 && (
      <Button variant="link" size="xs" className="h-auto p-0 text-xs" onClick={() => set(Math.min(max, value))}>
        {label} ({formatNumber(value)})
      </Button>
    );

  // Every day or once, picked at the top of the goods; a shipment already made stays one.
  const kind = (label: string, once: boolean) => (
    <Button variant={isOnce === once ? "secondary" : "ghost"} size="xs" className="text-xs" disabled={shipment !== null && !once} onClick={() => setOnce(once)}>
      {label}
    </Button>
  );

  return (
    <div className="bg-card p-1.5 text-xs text-card-foreground shadow-2xl ring-1 ring-foreground/20">
      <div className="flex flex-col gap-5 border border-foreground/25 px-7 py-6">
        {/* The heading: what the paper is and who it binds. */}
        <header className="flex flex-col items-center gap-1 border-b border-foreground/15 pb-4 text-center">
          <span className="text-[10px] tracking-[0.35em] text-muted-foreground uppercase">
            {exported ? "Charter of Export" : "Charter of Trade"}
            {isOnce && " · one shipment"}
          </span>
          <DialogTitle className="text-lg font-semibold">
            {from.name} <span className="text-muted-foreground">to</span> {exported ? port : to.name}
          </DialogTitle>
          <DialogDescription className="text-xs">
            {exported ? `for the sale of ${good} to merchants from overseas` : `for the carrying of ${good}`}
            {shipment !== null
              ? `: ${formatNumber(shipment.delivered)} of ${formatNumber(shipment.amount)} came so far`
              : current !== null && !isOnce && `, agreed at ${formatNumber(current.rate)} a day`}
          </DialogDescription>
        </header>

        <Clause number="I" title="The goods">
          {choices && (
            <div className="flex flex-wrap items-center gap-2">
              <span>To</span>
              <Select value={to.id} onValueChange={(id) => choices.onPick(id, resource.id)}>
                <SelectTrigger size="sm" className="w-40 text-xs" aria-label="To town">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent position="popper">
                  {choices.towns.map((t) => (
                    <SelectItem key={t.id} value={t.id} className="text-xs">{t.name}</SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <span>the good</span>
              <Select value={resource.id} onValueChange={(id) => choices.onPick(to.id, id)}>
                <SelectTrigger size="sm" className="w-32 text-xs" aria-label="Good">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent position="popper">
                  {choices.goods.map((g) => (
                    <SelectItem key={g.id} value={g.id} className="text-xs">{g.name}</SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          )}
          <div className="flex gap-1">
            {kind("Every day", false)}
            {kind("Once", true)}
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <span>{from.name} sends {exported ? port : to.name}</span>
            {isOnce && shipment !== null ? (
              <span className="font-semibold">{formatNumber(shipment.amount)} {good} once</span>
            ) : isOnce ? (
              <NumberStepper label="Amount" value={amount} min={1} max={maxRate * MONTH} step={100} unit={`${good} once`} onChange={setAmount} />
            ) : (
              <NumberStepper label="A day" value={rate} min={1} max={maxRate} step={10} unit={`${good} a day`} onChange={setRate} />
            )}
          </div>
          <p className="text-muted-foreground">
            {agreed > 0 && `Beside what is agreed, `}
            {!exported && <>{to.name} {short > 0 ? `is short ${formatNumber(short)} a day` : "has enough"} and holds {formatNumber(to.holds)};{" "}</>}
            {from.name} {spare > 0 ? `can spare ${formatNumber(spare)} a day` : "has none to spare"} and holds {formatNumber(from.holds)}.
          </p>
          {shipment === null && (
            <div className="flex flex-wrap gap-x-4">
              {isOnce ? (
                <>
                  {pick(`A month of what ${to.name} lacks`, short * MONTH, setAmount, maxRate * MONTH)}
                  {pick("A wagon load", capacity, setAmount, maxRate * MONTH)}
                </>
              ) : (
                <>
                  {pick(`What ${to.name} lacks`, short > 0 ? agreed + short : 0, setRate, maxRate)}
                  {pick(`What ${from.name} can spare`, spare > 0 ? agreed + spare : 0, setRate, maxRate)}
                </>
              )}
            </div>
          )}
          {isOnce
            ? shipment === null && amount > from.holds && (
                <Caution>{from.name} holds only {formatNumber(from.holds)}. It sends only what it holds above its own reserve, so the rest waits until it has it.</Caution>
              )
            : rate > canSpare && (
                <Caution>That is more than {from.name} can spare. It only ever gives what it holds above its own reserve, so less may come.</Caution>
              )}
          {exported && (
            <p className={!isOnce && rate + exported.otherExports > exported.shipsADay ? "text-warning-text" : "text-muted-foreground"}>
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
          ) : capacity === 0 ? (
            <Caution>Neither town keeps wagons to carry it.</Caution>
          ) : isOnce ? (
            <p>
              By ox-wagon, {formatDays(daysAway)} each way: {formatNumber(loads ?? 0)} load{loads === 1 ? "" : "s"} of {formatNumber(capacity)}.
              {shipmentDays !== null && ` With the ${formatNumber(wagonsKept)} wagons the two towns keep, all of it comes in within about ${formatDays(shipmentDays)}, if they are free.`}{" "}
              The shipment ends when all of it has come.
            </p>
          ) : (
            <>
              <p>
                By ox-wagon, {formatDays(daysAway)} each way. The first load comes in within about {formatDays(roundTrip ?? daysAway)}.
              </p>
              {wagonsNeeded !== null && (
                <p className="text-muted-foreground">
                  About {formatNumber(wagonsNeeded)} wagon{wagonsNeeded === 1 ? "" : "s"} of {formatNumber(capacity)} must be on the road for it.
                  The two towns keep {formatNumber(wagonsKept)}, {formatNumber(from.wagons.free + to.wagons.free)} at home today.
                </p>
              )}
              {wagonsNeeded !== null && wagonsNeeded > wagonsKept && <Caution>That is more wagons than both towns keep: it will fall behind.</Caution>}
            </>
          )}
        </Clause>

        <Clause number="III" title="Payment">
          {exported ? (
            unitPrice && cost !== null && from.kingdom !== null ? (
              <p>
                Merchants from overseas pay {Math.round(exported.buysAt * 100)}% of its price, {formatMoney(unitPrice.amount, unitPrice.name)} for
                each {good}, as it ships, into the treasury of {from.kingdom}.
              </p>
            ) : (
              <p className="text-muted-foreground">{from.name} is of no kingdom: what the merchants pay goes to no treasury.</p>
            )
          ) : unitPrice && cost !== null ? (
            <>
              <p>
                {to.kingdom} pays {from.kingdom} {formatMoney(unitPrice.amount, unitPrice.name)} for each {good}, on delivery
                {isOnce && `: ${formatMoney(cost, unitPrice.name)} in all`}.
              </p>
              {buyerTreasury && treasuryDays !== null && (
                <p className={treasuryDays < MONTH ? "text-warning-text" : "text-muted-foreground"}>
                  Its treasury holds {formatMoney(Math.floor(buyerTreasury.amount), buyerTreasury.name)}, enough for{" "}
                  {formatDays(treasuryDays)} of it. Loads it can't pay for are given unpaid.
                </p>
              )}
              {buyerTreasury && isOnce && buyerTreasury.amount < cost && (
                <Caution>Its treasury holds only {formatMoney(Math.floor(buyerTreasury.amount), buyerTreasury.name)}: loads it can't pay for are given unpaid.</Caution>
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

        {/* The overview: the terms in short, a day and a month, or in all for a shipment. */}
        {isOnce ? (
          <div className="grid grid-cols-[1fr_auto] gap-x-6 gap-y-1 border border-dashed border-foreground/30 px-4 py-3">
            <span className="text-[10px] tracking-[0.2em] text-muted-foreground uppercase">In short</span>
            <span className="text-right text-[10px] text-muted-foreground">in all</span>
            <Term label={resource.name}>{formatNumber(amount)}</Term>
            {unitPrice && cost !== null && <Term label={`${exported ? "Earned" : "Paid"}, ${unitPrice.name.toLowerCase()}`}>{formatSum(cost)}</Term>}
            {loads !== null && !atQuay && daysAway !== null && <Term label="Wagon loads">{formatNumber(loads)}</Term>}
          </div>
        ) : (
          <div className="grid grid-cols-[1fr_auto_auto] gap-x-6 gap-y-1 border border-dashed border-foreground/30 px-4 py-3">
            <span className="text-[10px] tracking-[0.2em] text-muted-foreground uppercase">In short</span>
            <span className="text-right text-[10px] text-muted-foreground">a day</span>
            <span className="text-right text-[10px] text-muted-foreground">a month</span>
            <Term label={resource.name}>{formatNumber(rate)}</Term>
            <span className="text-right font-semibold tabular-nums">{formatNumber(rate * MONTH)}</span>
            {unitPrice && cost !== null && (
              <>
                <Term label={`${exported ? "Earned" : "Paid"}, ${unitPrice.name.toLowerCase()}`}>{formatSum(cost)}</Term>
                <span className="text-right font-semibold tabular-nums">{formatSum(cost * MONTH)}</span>
              </>
            )}
            {wagonsNeeded !== null && (
              <>
                <Term label="Wagons on the road">{formatNumber(wagonsNeeded)}</Term>
                <span />
              </>
            )}
          </div>
        )}

        <div className="grid grid-cols-2 gap-8 pt-2">
          <Signature party={from} role="sends" />
          {exported ? <Signature party={to} role="ships" name={port} /> : <Signature party={to} role="receives" />}
        </div>

        <footer className="flex items-center gap-2 border-t border-foreground/15 pt-4">
          {existing !== null && (
            <Button variant="ghost" size="sm" onClick={() => onEnd(existing.id)}>
              {shipment !== null ? "Cancel shipment" : "End agreement"}
            </Button>
          )}
          <span className="flex-1" />
          <Button variant="ghost" size="sm" onClick={onCancel}>
            {current !== null ? "Close" : "Cancel"}
          </Button>
          {shipment === null && (
            <Button size="sm" disabled={daysAway === null || (!isOnce && rate === existing?.rate)} onClick={() => onAgree(isOnce ? amount : rate, isOnce)}>
              {isOnce ? "Agree to send it" : existing !== null ? "Agree to the new terms" : "Agree"}
            </Button>
          )}
        </footer>
      </div>
    </div>
  );
};

/**
 * A trade agreement drawn up as a paper contract in the middle of the screen: which town sends which good to which,
 * how much a day or once (to adjust), how it is carried and paid for, an overview a day and a month or in all, and a
 * button to agree. A shipment already made shows how much of it came, and can only be cancelled.
 */
const AgreementContract = ({ draft, maxRate, onAgree, onEnd, onCancel, startOnce, choices }: AgreementContractProps) => (
  <Dialog open={draft !== null} onOpenChange={(open) => !open && onCancel()}>
    <DialogContent showCloseButton={false} className="max-w-[calc(100%-2rem)] bg-transparent p-0 ring-0 sm:max-w-xl">
      {draft && (
        <Contract key={choices ? "choosing" : draft.current?.once ? draft.current.id : `${draft.export ? "export:" : ""}${draft.from.id}>${draft.to.id}:${draft.resource.id}`} draft={draft} maxRate={maxRate} onAgree={onAgree} onEnd={onEnd} onCancel={onCancel} startOnce={startOnce} choices={choices} />
      )}
    </DialogContent>
  </Dialog>
);

export default AgreementContract;
