import { useState } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { ResourceRefView, TownRefView } from "@/types";

interface AgreementFormProps {
  towns: TownRefView[];
  resources: ResourceRefView[];
  /** What there is to know about the trade picked, such as how much one town lacks and the other has to spare; null for nothing. */
  hint: (fromId: string, toId: string, resourceId: string) => string | null;
  /** Draw up the agreement picked, to settle how much a day and agree to it. */
  onDraft: (fromId: string, toId: string, resourceId: string) => void;
}

/** One line to start an agreement: which town sends which good to which. How much a day is settled on the contract it draws up. */
const AgreementForm = ({ towns, resources, hint, onDraft }: AgreementFormProps) => {

  const [fromId, setFromId] = useState("");
  const [toId, setToId] = useState("");
  const [resourceId, setResourceId] = useState("");
  const ready = fromId !== "" && toId !== "" && resourceId !== "" && fromId !== toId;

  const pick = (from: string, to: string, resource: string) => {
    setFromId(from);
    setToId(to);
    setResourceId(resource);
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
        <Button size="sm" disabled={!ready} onClick={() => onDraft(fromId, toId, resourceId)}>
          Draw up agreement…
        </Button>
      </div>
      <p className="text-muted-foreground">
        {fromId !== "" && fromId === toId ? "Pick two different towns." : ready ? hint(fromId, toId, resourceId) ?? "" : "Pick two towns and a good."}
      </p>
    </div>
  );
};

export default AgreementForm;
