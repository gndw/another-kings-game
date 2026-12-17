import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import { Button } from "@/parts/core/components/ui/button";
import type { AgreementView, BuildingStatsView, BuildingView, LandGroundView } from "@/types";
import { formatAmounts, formatCoins, formatNextBatch, formatNumber, formatPace, formatPeriod } from "@/utils/format";
import { efficiencyOf, staffOf, statsOf, type StoreRow, type TradeGood } from "@/utils/settlement";
import AgreementList from "../../level-1/AgreementList/AgreementList";
import FactList from "../../level-1/FactList/FactList";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";
import PolicyCard from "../../level-1/PolicyCard/PolicyCard";
import Section from "../../level-1/Section/Section";
import StockpileCard from "../../level-1/StockpileCard/StockpileCard";
import TradeList from "../../level-1/TradeList/TradeList";
import WarningText from "../../level-1/WarningText/WarningText";

interface BuildingPanelProps {
  building: BuildingView;
  subBuildings: BuildingView[];
  stats: BuildingStatsView[] | null;
  ground: LandGroundView | null;
  stores: StoreRow[];
  surplus: TradeGood[];
  demand: TradeGood[];
  agreements: AgreementView[];
  settlementId: string;
  onDraftToSend: (resourceId: string, townId: string) => void;
  onDraftToGet: (resourceId: string, townId: string) => void;
  onDraftExport: (resourceId: string, portTownId: string) => void;
  onSendGoods: () => void;
  onOpenAgreement: (agreement: AgreementView) => void;
  onSetReserveDays: (days: number) => void;
  onEditing: (isEditing: boolean) => void;
  onMouseEnter: () => void;
  onMouseLeave: () => void;
}

const BuildingPanel = ({ building, subBuildings, stats: allStats, ground, stores, surplus, demand, agreements, settlementId, onDraftToSend, onDraftToGet, onDraftExport, onSendGoods, onOpenAgreement, onSetReserveDays, onEditing, onMouseEnter, onMouseLeave }: BuildingPanelProps) => {

  const work = subBuildings[0] ?? building;
  const stats = statsOf(work, allStats);
  const { stockpile, reserve, demands, overflowLosses, production, supplied, acres, retails, trades, wagons, port } = work;
  const played = stats && stats.days > 0 ? stats : null;
  const parts = [building, ...subBuildings];
  const efficiency = efficiencyOf(building, parts, allStats);
  const staff = staffOf(building, parts);
  const workers = staff.workers.map((w): [string, string] => [`${w.name}${w.count === 1 ? "" : "s"}`, `${formatNumber(w.assigned)} / ${formatNumber(w.count)}`]);
  const full = stockpile && stockpile.capacity > 0 ? Math.floor((stockpile.used / stockpile.capacity) * 100) : 0;

  const describeDaysLeft = (resourceId: string): string => {
    const days = stores.find((r) => r.id === resourceId)?.daysLeft ?? null;
    return days === null ? "" : `: ${formatNumber(days)} day${days === 1 ? "" : "s"} left`;
  };

  return (
    <div className="shrink-0 pr-3" onMouseEnter={onMouseEnter} onMouseLeave={onMouseLeave}>
      <Card className="max-h-[calc(100vh-7rem)] w-[440px] gap-2 overflow-y-auto rounded-sm border bg-card py-3 text-xs shadow-[0_8px_24px_rgba(0,0,0,0.12)] ring-0">
        <CardHeader className="px-3">
          <CardTitle className="text-sm font-semibold tracking-wider uppercase">
            {building.kind.name}
            {subBuildings.length === 0 && building.count > 1 && <span className="font-normal text-muted-foreground"> ×{formatNumber(building.count)}</span>}
          </CardTitle>
          <CardDescription className="text-xs">{building.description}</CardDescription>
        </CardHeader>
        <CardContent className="flex flex-col gap-2.5 px-3">
          {staff.needed > 0 && (
            <Section title="Employment">
              <FactList
                facts={[
                  ["Efficiency", efficiency === null ? "–" : `${Math.round(efficiency * 100)}%`],
                  ...workers,
                ]}
              />
            </Section>
          )}
          {subBuildings.map((c) => {
            const e = efficiencyOf(c, parts, allStats);
            const cStaff = staffOf(c, parts);
            return (
              <Section key={c.kind.id} title={c.kind.name} aside={<span className="text-sm font-semibold text-foreground">×{formatNumber(c.count)}</span>}>
                <p className="mb-1 text-muted-foreground">{c.description}</p>
                <FactList
                  facts={[
                    ["Efficiency", e === null ? (c.enabled ? "–" : "turned off") : `${Math.round(e * 100)}%`],
                    ["Workers", cStaff.needed > 0 ? `${formatNumber(cStaff.assigned)} / ${formatNumber(cStaff.needed)}` : null],
                  ]}
                />
              </Section>
            );
          })}
          {production && (
            <Section title="Production" aside={formatPeriod(stats && [stats])}>
              <FactList
                facts={[
                  ["Made", played ? formatAmounts(played.produced) : "–"],
                  ["Pace", played && production.perDays !== null ? formatPace(production.pace, played.days) : null],
                  ["Used", played && played.consumed.length > 0 ? formatAmounts(played.consumed) : null],
                  ["Supplies", supplied === null ? null : `${Math.floor(supplied * 100)}% of what it needs`],
                  ["Land", acres !== null && ground ? `${formatNumber(acres)} of ${formatNumber(ground.acres)} acres of ${ground.name.toLowerCase()}` : null],
                ]}
              />
              <p className="mt-1 text-muted-foreground tabular-nums">{formatNextBatch(production)}</p>
            </Section>
          )}
          {retails && (
            <Section title="Sales" aside={formatPeriod(stats && [stats])}>
              <FactList
                facts={[
                  ["Sold", played ? formatAmounts(played.sold) : "–"],
                  ["Earned", played ? formatCoins(played.earned) : "–"],
                  ["Sellers", played?.moved && played.moved.capacity > 0 ? `${Math.floor((played.moved.used / played.moved.capacity) * 100)}% busy` : "–"],
                ]}
              />
            </Section>
          )}
          {port && (
            <>
              <Section title="Shipping" aside={formatPeriod(stats && [stats])}>
                <FactList
                  facts={[
                    ["Shipped", played ? formatAmounts(played.sold) : "–"],
                    ["Earned", played ? formatCoins(played.earned) : "–"],
                    ["Quays", played?.moved && played.moved.capacity > 0 ? `${Math.floor((played.moved.used / played.moved.capacity) * 100)}% busy` : "–"],
                    ["Ships", `up to ${formatNumber(port.shipsADay)} a day, of ${formatNumber(port.fullShipsADay)} fully staffed`],
                    ["Pays", `${Math.round(port.buysAt * 100)}% of the price, to the exporter's kingdom`],
                  ]}
                />
              </Section>
              <Section title="Hold" aside={`${formatNumber(port.hold.reduce((n, g) => n + g.amount, 0))} / ${formatNumber(port.holdLimit)}`}>
                <p className="text-muted-foreground">{port.hold.length > 0 ? formatAmounts(port.hold) : "Empty"}. When it holds a week of shipping, exports wait.</p>
              </Section>
              <Section title="Exports" aside="a day">
                <AgreementList
                  agreements={agreements.filter((a) => a.export && a.to.id === settlementId)}
                  settlementId={settlementId}
                  emptyText="No town exports through it. Export a surplus from a Trading Hall."
                  onOpen={onOpenAgreement}
                />
              </Section>
            </>
          )}
          {trades && (
            <>
              <Section title="Surplus" aside="a day">
                <TradeList
                  goods={surplus}
                  emptyText="No surplus"
                  noTownsText="No other town is short of it"
                  draftLabel={(good, town) => `Draw up sending ${good} to ${town}, every day or once`}
                  onDraft={onDraftToSend}
                  onDraftExport={onDraftExport}
                />
              </Section>
              <Section title="Demand" aside="a day">
                <TradeList
                  goods={demand}
                  emptyText="Short of nothing"
                  noTownsText="No other town has a surplus"
                  draftLabel={(good, town) => `Draw up getting ${good} from ${town}, every day or once`}
                  onDraft={onDraftToGet}
                />
              </Section>
              <Section title="Agreements" aside="a day">
                <AgreementList
                  agreements={agreements.filter((a) => !a.export || a.from.id === settlementId)}
                  settlementId={settlementId}
                  onOpen={onOpenAgreement}
                />
                <Button variant="outline" size="xs" className="mt-2 text-xs" onClick={onSendGoods}>
                  Send goods…
                </Button>
              </Section>
            </>
          )}
          {wagons && (
            <Section title="Wagons">
              <FactList
                facts={[
                  ["Wagons", `${formatNumber(wagons.count)}, ${formatNumber(wagons.capacity)} each`],
                  ["Carters for", `${formatNumber(wagons.usable)}`],
                  ["On the road", formatNumber(wagons.out)],
                  ["Last trips", wagons.filled === null ? "none yet" : `${Math.round(wagons.filled * 100)}% full on average`],
                ]}
              />
            </Section>
          )}
          {stockpile && (
            <Section title="Storage" aside={`${full}% full`}>
              <StockpileCard stockpile={stockpile} />
              {overflowLosses.length > 0 && (
                <div className="mt-1">
                  <WarningText>No room: loses {formatAmounts(overflowLosses)} a day</WarningText>
                </div>
              )}
            </Section>
          )}
          {reserve && (
            <Section title="Policy">
              <div className="flex flex-col gap-2">
                <PolicyCard
                  title="Reserve days"
                  description="How many days of what the town uses to keep in store. For grain, the days until the next harvest are added."
                  control={<NumberStepper label="Reserve days" value={reserve.days} min={1} max={reserve.maxDays} onChange={onSetReserveDays} onEditing={onEditing} />}
                >
                  {demands.length === 0 && <p>The reserve is full</p>}
                  {demands.map((d) => (
                    <WarningText key={d.id}>Short of it by {formatAmounts([d])}{describeDaysLeft(d.id)}</WarningText>
                  ))}
                </PolicyCard>
              </div>
            </Section>
          )}
        </CardContent>
      </Card>
    </div>
  );
};

export default BuildingPanel;
