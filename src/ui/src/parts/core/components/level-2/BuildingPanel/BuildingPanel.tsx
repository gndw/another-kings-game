import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import { Button } from "@/parts/core/components/ui/button";
import type { AgreementView, BuildingStatsView, BuildingView, LandGroundView } from "@/types";
import { formatAmounts, formatCoins, formatNextBatch, formatNumber, formatPace, formatPeriod } from "@/utils/format";
import type { StoreRow, TradeGood } from "@/utils/settlement";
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
  /** What it did over the last week; null while loading. */
  stats: BuildingStatsView | null;
  /** The ground it stands on; null if it needs none. */
  ground: LandGroundView | null;
  /** What its town holds and how long that lasts (`storeRows`). */
  stores: StoreRow[];
  /** For the trading hall: its town's surplus and who is short of it (`tradeSurplus`). */
  surplus: TradeGood[];
  /** For the trading hall: what its town is short of and who has a surplus of it (`tradeDemand`). */
  demand: TradeGood[];
  /** For the trading hall: the agreements its town sends or gets goods by. */
  agreements: AgreementView[];
  /** The id of its town. */
  settlementId: string;
  /** Draw up an agreement that the town sends another a good, or gets it from it. */
  onDraftToSend: (resourceId: string, townId: string) => void;
  onDraftToGet: (resourceId: string, townId: string) => void;
  /** Draw up an agreement that the town exports a good through the port of a town (maybe its own). */
  onDraftExport: (resourceId: string, portTownId: string) => void;
  /** Draw up sending any good the town holds to any town, from the contract itself. */
  onSendGoods: () => void;
  /** Open an agreement's contract, to change or end it there. */
  onOpenAgreement: (agreement: AgreementView) => void;
  onSetReserveDays: (days: number) => void;
  /** Whether the player is typing in it. */
  onEditing: (isEditing: boolean) => void;
  onMouseEnter: () => void;
  onMouseLeave: () => void;
}

/**
 * A building up close, beside the land panel: what it is for, who works there, what it makes, sells or holds, and the policies the player sets for it.
 * The space around the card counts as part of it, so the mouse can cross over from the land panel.
 */
const BuildingPanel = ({ building, stats, ground, stores, surplus, demand, agreements, settlementId, onDraftToSend, onDraftToGet, onDraftExport, onSendGoods, onOpenAgreement, onSetReserveDays, onEditing, onMouseEnter, onMouseLeave }: BuildingPanelProps) => {

  const { stockpile, reserve, demands, overflowLosses, staffNeeded, production, supplied, acres, retails, trades, wagons, port } = building;
  // Before the first day has passed there is nothing to add up.
  const played = stats && stats.days > 0 ? stats : null;
  // The same as on its line in the land panel: the average of the last week.
  const efficiency = building.enabled ? (stats?.efficiency ?? null) : null;
  // A line for each class its workers come from, such as "Peasants: 4 / 4".
  const workers = building.workers.map((w): [string, string] => [`${w.name}${w.count === 1 ? "" : "s"}`, `${formatNumber(w.assigned)} / ${formatNumber(w.count)}`]);
  const full = stockpile && stockpile.capacity > 0 ? Math.floor((stockpile.used / stockpile.capacity) * 100) : 0;

  /** How long the town can live on what it holds of a good, such as ": 26 days left". */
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
            {building.count > 1 && <span className="font-normal text-muted-foreground"> ×{formatNumber(building.count)}</span>}
          </CardTitle>
          <CardDescription className="text-xs">{building.description}</CardDescription>
        </CardHeader>
        <CardContent className="flex flex-col gap-2.5 px-3">
          {staffNeeded > 0 && (
            <Section title="Employment">
              <FactList
                facts={[
                  ["Efficiency", efficiency === null ? "–" : `${Math.round(efficiency * 100)}%`],
                  ...workers,
                ]}
              />
            </Section>
          )}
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
