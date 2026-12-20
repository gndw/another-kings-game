import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { TownChoiceView } from "@/types";

interface PendingTarget {
  value: string;
  label: string;
}

interface PendingLinksProps {
  title: string;
  towns: TownChoiceView[];
  targets: PendingTarget[];
  placeholder: string;
  emptyTargets: string;
  editable: boolean;
  onPick: (townId: string, target: string) => void;
  onEditing?: (isEditing: boolean) => void;
}

const PendingLinks = ({ title, towns, targets, placeholder, emptyTargets, editable, onPick, onEditing }: PendingLinksProps) => {

  if (towns.length === 0) return null;

  return (
    <div className="flex flex-col gap-1.5 rounded-sm border border-dashed p-1.5">
      <h4 className="text-[10px] tracking-[0.15em] text-warning-text uppercase">{title}</h4>
      {towns.map((t) => (
        <div key={t.id} className="flex flex-col gap-1">
          <span className="font-semibold">
            {t.name}
            {!t.own && <span className="ml-1.5 font-normal text-muted-foreground">{t.kingdom}</span>}
          </span>
          {editable && targets.length > 0 && (
            <Select value="" onValueChange={(target) => onPick(t.id, target)} onOpenChange={onEditing}>
              <SelectTrigger size="sm" className="w-full text-xs" aria-label={`${placeholder} ${t.name}`}>
                <SelectValue placeholder={placeholder} />
              </SelectTrigger>
              <SelectContent position="popper">
                {targets.map((target) => (
                  <SelectItem key={target.value} value={target.value} className="text-xs">
                    {target.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
          {targets.length === 0 && <p className="text-muted-foreground">{emptyTargets}</p>}
        </div>
      ))}
    </div>
  );
};

export default PendingLinks;
