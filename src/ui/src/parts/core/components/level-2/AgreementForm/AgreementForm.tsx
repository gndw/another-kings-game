import { useState } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { ResourceRefView, TownRefView } from "@/types";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";

interface AgreementFormProps {
  towns: TownRefView[];
  resources: ResourceRefView[];
  /** The most a day can be set to. */
  maxRate: number;
  /** What there is to know about the trade picked, such as how much one town lacks and the other has to spare; null for nothing. */
  hint: (fromId: string, toId: string, resourceId: string) => string | null;
  /** What to suggest a day for the trade picked: as much as one lacks and the other can spare. */
  suggestRate: (fromId: string, toId: string, resourceId: string) => number;
  onAgree: (fromId: string, toId: string, resourceId: string, rate: number) => void;
}

/** One line to make an agreement: which town sends which good to which, and how much a day. */
const AgreementForm = ({ towns, resources, maxRate, hint, suggestRate, onAgree }: AgreementFormProps) => {

  const [fromId, setFromId] = useState("");
  const [toId, setToId] = useState("");
  const [resourceId, setResourceId] = useState("");
  const [rate, setRate] = useState(100);
  const ready = fromId !== "" && toId !== "" && resourceId !== "" && fromId !== toId;

  // Picking the trade suggests how much a day.
  const pick = (from: string, to: string, resource: string) => {
    setFromId(from);
    setToId(to);
    setResourceId(resource);
    if (from && to && resource && from !== to) setRate(Math.max(1, suggestRate(from, to, resource)));
  };

  const townSelect = (label: string, value: string, onPick: (id: string) => void) => (
    <Select value={value} onValueChange={onPick}>
      <SelectTrigger size="sm" className="w-40 text-xs" aria-label={label}>
        <SelectValue placeholder={label} />
      </SelectTrigger>
      <SelectContent position="popper">
        {towns.map((t) => (
          <SelectItem key={t.id} value={t.id} className="text-xs">{t.name}</SelectItem>
        ))}
      </SelectContent>
    </Select>
  );

  return (
    <div className="flex flex-col gap-1.5 text-xs">
      <div className="flex flex-wrap items-center gap-2">
        {townSelect("From town", fromId, (id) => pick(id, toId, resourceId))}
        <span className="text-muted-foreground">sends</span>
        {townSelect("To town", toId, (id) => pick(fromId, id, resourceId))}
        <Select value={resourceId} onValueChange={(id) => pick(fromId, toId, id)}>
          <SelectTrigger size="sm" className="w-32 text-xs" aria-label="Good">
            <SelectValue placeholder="Good" />
          </SelectTrigger>
          <SelectContent position="popper">
            {resources.map((r) => (
              <SelectItem key={r.id} value={r.id} className="text-xs">{r.name}</SelectItem>
            ))}
          </SelectContent>
        </Select>
        <NumberStepper label="A day" value={rate} min={1} max={maxRate} step={10} unit="a day" onChange={setRate} />
        <Button size="sm" disabled={!ready} onClick={() => onAgree(fromId, toId, resourceId, rate)}>
          Agree
        </Button>
      </div>
      <p className="text-muted-foreground">
        {fromId !== "" && fromId === toId ? "Pick two different towns." : ready ? hint(fromId, toId, resourceId) ?? "" : "Pick two towns and a good."}
      </p>
    </div>
  );
};

export default AgreementForm;
