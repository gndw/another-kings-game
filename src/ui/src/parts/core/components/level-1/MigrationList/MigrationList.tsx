import type { MigrationGroupView, MigrationView, TravelView } from "@/types";
import { formatNumber } from "@/utils/format";
import { householdsText, reasonText } from "@/utils/migration";

interface MigrationListProps {
  migration: MigrationView;
}

const HEAD = "text-[10px] tracking-wider text-muted-foreground uppercase";

const Groups = ({ title, way, groups }: { title: string; way: string; groups: MigrationGroupView[] }) => (
  <div className="flex flex-col gap-0.5">
    <span className={HEAD}>{title}</span>
    {groups.length === 0 ? (
      <span className="text-muted-foreground">No one</span>
    ) : (
      groups.map((g) => (
        <div key={`${g.town}-${g.class}-${g.reason}`} className="flex justify-between gap-4">
          <span className="truncate">
            {way} {g.town} <span className="text-muted-foreground">· {reasonText(g.reason)}</span>
          </span>
          <span className="text-right tabular-nums">{householdsText(g.households, g.people, g.class)}</span>
        </div>
      ))
    )}
  </div>
);

const Trips = ({ title, way, trips }: { title: string; way: string; trips: TravelView[] }) =>
  trips.length > 0 && (
    <div className="flex flex-col gap-0.5">
      <span className={HEAD}>{title}</span>
      {trips.map((t) => (
        <div key={`${t.town}-${t.class}`} className="flex justify-between gap-4">
          <span className="truncate">
            {way} {t.town} <span className="text-muted-foreground">· next in {formatNumber(t.daysLeft)} day{t.daysLeft === 1 ? "" : "s"}</span>
          </span>
          <span className="text-right tabular-nums">{householdsText(t.households, t.people, t.class)}</span>
        </div>
      ))}
    </div>
  );

const MigrationList = ({ migration }: MigrationListProps) => (
  <div className="flex flex-col gap-3">
    <Groups title="Came" way="from" groups={migration.arrived} />
    <Groups title="Left" way="to" groups={migration.left} />
    <Trips title="On the road here" way="from" trips={migration.coming} />
    <Trips title="On the road away" way="to" trips={migration.going} />
  </div>
);

export default MigrationList;
