import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/parts/core/components/ui/card";
import type { BuildingStatsView, BuildingView } from "@/types";
import { formatAmounts, formatNumber } from "@/utils/format";
import type { StoreRow } from "@/utils/settlement";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";
import PolicyCard from "../../level-1/PolicyCard/PolicyCard";
import Section from "../../level-1/Section/Section";
import StockpileCard from "../../level-1/StockpileCard/StockpileCard";
import WarningText from "../../level-1/WarningText/WarningText";
import StorageSplit from "../StorageSplit/StorageSplit";

interface BuildingPanelProps {
  building: BuildingView;
  /** What it did over the last week; null while loading. */
  stats: BuildingStatsView | null;
  /** What its town holds and how long that lasts (`storeRows`). */
  stores: StoreRow[];
  onSetReserveDays: (days: number) => void;
  /** Keep a percentage of its room for one resource alone. */
  onSetStorageShare: (resourceId: string, percent: number) => void;
  /** Whether the player is typing in it. */
  onEditing: (isEditing: boolean) => void;
  onMouseEnter: () => void;
  onMouseLeave: () => void;
}

/**
 * A building up close, beside the land panel: what it is for, who works there, what it holds and the policies the player sets for it.
 * The space around the card counts as part of it, so the mouse can cross over from the land panel.
 */
const BuildingPanel = ({ building, stats, stores, onSetReserveDays, onSetStorageShare, onEditing, onMouseEnter, onMouseLeave }: BuildingPanelProps) => {

  const { stockpile, reserve, demands, overflowLosses, storageShares, staffAssigned, staffNeeded } = building;
  // The same as on its line in the land panel: the average of the last week.
  const efficiency = building.enabled ? (stats?.efficiency ?? null) : null;
  // The classes its workers come from, such as "Peasants".
  const classes = building.workers.map((w) => `${w.name}${w.count === 1 ? "" : "s"}`).join(", ");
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
              <dl className="grid grid-cols-[1fr_auto] gap-y-0.5 tabular-nums">
                <dt className="font-semibold">Efficiency</dt>
                <dd className="text-right">{efficiency === null ? "–" : `${Math.round(efficiency * 100)}%`}</dd>
                <dt className="font-semibold">Workers</dt>
                <dd className="text-right">{formatNumber(staffAssigned)} / {formatNumber(staffNeeded)} {classes}</dd>
              </dl>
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
                {stockpile && storageShares.length > 0 && (
                  <PolicyCard
                    title="Storage segregation"
                    description="Room kept for one good alone. What doesn't fit there goes into the shared room, and what doesn't fit there either lies outside and is soon lost."
                  >
                    <StorageSplit shares={storageShares} capacity={stockpile.capacity} onSetShare={onSetStorageShare} onEditing={onEditing} />
                  </PolicyCard>
                )}
              </div>
            </Section>
          )}
        </CardContent>
      </Card>
    </div>
  );
};

export default BuildingPanel;
