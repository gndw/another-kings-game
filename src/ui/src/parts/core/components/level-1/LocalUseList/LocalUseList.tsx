import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { LocalUseRef, LocalUseView } from "@/types";
import { formatNumber } from "@/utils/format";
import { localUseKey } from "@/utils/stock";
import WarningText from "../WarningText/WarningText";

interface UseTarget {
  value: string;
  label: string;
}

interface LocalUseListProps {
  uses: LocalUseView[];
  here: string;
  targets: UseTarget[];
  period: string;
  editable: boolean;
  onMove: (local: LocalUseRef, target: string) => void;
  onEditing?: (isEditing: boolean) => void;
}

const LocalUseList = ({ uses, here, targets, period, editable, onMove, onEditing }: LocalUseListProps) => {

  const elsewhere = targets.filter((t) => t.value !== here);

  return (
    <div className="flex flex-col gap-1.5">
      {uses.map((u) => {
        const short = u.local.kind === "building" && u.needADay > 0 && u.today < u.needADay;
        return (
          <div key={localUseKey(u.local)} className="flex flex-col gap-0.5 rounded-sm border border-dashed bg-card p-1.5">
            <span className="min-w-0 truncate font-semibold">
              {u.name}
              {u.count > 1 && <span className="ml-1.5 font-normal text-muted-foreground">×{formatNumber(u.count)}</span>}
              <span className="ml-1.5 font-normal text-muted-foreground">{u.local.kind === "households" ? "via the market" : "own use"}</span>
            </span>
            <p className="text-muted-foreground tabular-nums">
              supplies {formatNumber(u.today)} today · {formatNumber(u.used)} {period}
              {u.needADay > 0 && ` · needs ${formatNumber(u.needADay)} a day`}
            </p>
            {short && <WarningText oneLine>short: got {formatNumber(u.today)} of {formatNumber(u.needADay)} today</WarningText>}
            {editable && elsewhere.length > 0 && (
              <Select value="" onValueChange={(target) => onMove(u.local, target)} onOpenChange={onEditing}>
                <SelectTrigger size="sm" className="w-full text-xs" aria-label={`Supply ${u.name} from`}>
                  <SelectValue placeholder="Supply from…" />
                </SelectTrigger>
                <SelectContent position="popper">
                  {elsewhere.map((t) => (
                    <SelectItem key={t.value} value={t.value} className="text-xs">
                      {t.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            )}
          </div>
        );
      })}
    </div>
  );
};

export default LocalUseList;
