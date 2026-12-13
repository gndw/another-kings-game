import { useState, type ReactNode } from "react";
import { Button } from "@/parts/core/components/ui/button";
import type { BuildingView, CoinsView, SettlementRowView, SiteView } from "@/types";
import { formatNumber } from "@/utils/format";
import CoinAmounts from "../CoinAmounts/CoinAmounts";
import NumberStepper from "../NumberStepper/NumberStepper";
import Section from "../Section/Section";

interface BuildingCardProps {
  building: BuildingView;
  settlement: SettlementRowView;
  /** Order this many more of it. */
  onBuild: (count: number) => void;
}

const times = (coins: CoinsView[], n: number): CoinsView[] => coins.map((c) => ({ ...c, amount: c.amount * n }));

const plural = (n: number, one: string): string => `${formatNumber(n)} ${one}${n === 1 ? "" : "s"}`;

/** How far one being built is, or what it waits for. */
const siteStatus = (s: SiteView): string => {
  if (s.lacks.length > 0) return `waiting for ${s.lacks.map((g) => `${formatNumber(g.amount)} ${g.name.toLowerCase()}`).join(", ")}`;
  if (s.builders === 0) return s.done > 0 ? "no builders" : "waiting for builders";
  const left = s.daysLeft === null ? "" : ` · ${plural(s.daysLeft, "day")} left`;
  return `${Math.floor(s.done * 100)}% · ${s.builders} of ${s.buildersNeeded} builders${left}`;
};

const Row = ({ name, children }: { name: string; children: ReactNode }) => (
  <div className="flex items-baseline justify-between gap-3">
    <dt className="shrink-0 text-muted-foreground">{name}</dt>
    <dd className="text-right">{children}</dd>
  </div>
);

/** What a building is for, the ones being built, and, if the player can build more, what that takes and brings. */
const BuildingCard = ({ building, settlement, onBuild }: BuildingCardProps) => {

  const [count, setCount] = useState(1);
  const { kind, sites, construction } = building;
  const name = kind.name.toLowerCase();
  const jobless = settlement.households.count - settlement.households.employed;

  // Those without a job build it, then work in it: more of them than there are can't be found. Workers the
  // town is already waiting for come first.
  const taken = sites.reduce((sum, s) => sum + s.buildersNeeded - s.builders, 0) + building.staffNeeded - building.staffAssigned;
  const free = Math.max(jobless - taken, 0);
  // Those at the same point share a line.
  const statuses = [...sites.map(siteStatus).reduce((all, s) => all.set(s, (all.get(s) ?? 0) + 1), new Map<string, number>())];
  const inStore = (id: string) => settlement.stockpile.goods.find((g) => g.id === id)?.amount ?? 0;

  // From those that stand now to when everything is built, what was ordered before too.
  const change = (each: number) => (
    <>
      <span className="text-muted-foreground">{formatNumber(each * building.count)} → </span>
      <span className="font-semibold">{formatNumber(each * (building.count + sites.length + count))}</span>
    </>
  );

  return (
    <div className="flex flex-col gap-2.5 text-xs tabular-nums">
      <div>
        <h3 className="text-sm font-semibold tracking-wider uppercase">
          {kind.name} <span className="font-normal text-muted-foreground">×{formatNumber(building.count)}</span>
        </h3>
        <p className="mt-1 text-muted-foreground">{building.description}</p>
      </div>
      {sites.length > 0 && (
        <Section title="Being built" aside={sites.length > 1 ? formatNumber(sites.length) : undefined}>
          <ul className="flex max-h-24 flex-col gap-0.5 overflow-y-auto">
            {statuses.map(([status, n]) => (
              <li key={status}>{n > 1 && `${formatNumber(n)} × `}{status}</li>
            ))}
          </ul>
        </Section>
      )}
      {construction && (
        <>
          <Section title="Build more">
            <div className="flex items-center justify-between">
              <NumberStepper value={count} min={1} max={construction.mostAtOnce} label={`How many to build: ${name}`} onChange={setCount} />
              <Button
                size="sm"
                className="text-xs"
                onClick={() => {
                  onBuild(count);
                  setCount(1);
                }}
              >
                Build {plural(count, name)}
              </Button>
            </div>
          </Section>
          <Section title="Effect" aside={sites.length > 0 ? "once all are built" : "once built"}>
            <dl className="flex flex-col gap-0.5">
              {construction.adds.sales !== null && <Row name="Can sell a day">{change(construction.adds.sales)} goods</Row>}
              {construction.adds.shelves !== null && <Row name="Shelves hold">{change(construction.adds.shelves)} goods</Row>}
              <Row name="Jobs">{change(construction.adds.jobs)}</Row>
              <Row name="Wages a day">
                <span className="inline-flex gap-1">+<CoinAmounts coins={times(construction.adds.wages, sites.length + count)} /></span>
              </Row>
            </dl>
          </Section>
          <Section title="Takes">
            <dl className="flex flex-col gap-0.5">
              {construction.materials.map((m) => {
                const needed = m.amount * count;
                return (
                  <Row key={m.id} name={m.name}>
                    {formatNumber(needed)}
                    <span className="text-muted-foreground">{` · ${inStore(m.id) > 0 ? formatNumber(inStore(m.id)) : "none"} in store${inStore(m.id) >= needed ? "" : inStore(m.id) > 0 ? ", rest sent for" : ", sent for"}`}</span>
                  </Row>
                );
              })}
              <Row name="Builders">{count > 1 && `${count} × `}{construction.builders} for {plural(construction.days, "day")} or more</Row>
              <Row name="Their wages"><CoinAmounts coins={times(construction.wages, count)} /></Row>
            </dl>
            {free < construction.builders * count && (
              <p className="mt-1.5 font-semibold">
                {free === 0 ? "No household is free" : `Only ${plural(free, "household")} free`} to build and work there: {count > 1 ? "some" : "it"} will have to wait.
              </p>
            )}
          </Section>
        </>
      )}
    </div>
  );
};

export default BuildingCard;
