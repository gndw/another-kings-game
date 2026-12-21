import { ArrowDownIcon, ArrowUpIcon, XIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { TownChoiceView, TradeLinkRef, TradeLinkView } from "@/types";
import { formatNumber } from "@/utils/format";
import { dealText, isProblem, linkRef, routeText, shortText, theirsText, underwayText, type LinkSide } from "@/utils/stock";
import WarningText from "../WarningText/WarningText";

interface TradeLinkListProps {
  side: LinkSide;
  links: TradeLinkView[];
  towns: TownChoiceView[];
  ports: TownChoiceView[];
  blocked: string[];
  period: string;
  editable: boolean;
  onChange: (links: TradeLinkRef[]) => void;
  onAdd: (link: TradeLinkRef) => void;
  onOpenAgreement: (link: TradeLinkView) => void;
  onEditing?: (isEditing: boolean) => void;
}

const verb = (side: LinkSide, kind: "town" | "port"): string => (side === "export" ? "sends" : kind === "port" ? "buys" : "gets");

const TradeLinkList = ({ side, links, towns, ports, blocked, period, editable, onChange, onAdd, onOpenAgreement, onEditing }: TradeLinkListProps) => {

  const refs = links.map(linkRef);
  const linked = (kind: "town" | "port", id: string) => refs.some((l) => l.kind === kind && l.town === id);
  const freeTowns = towns.filter((t) => !linked("town", t.id) && !blocked.includes(t.id));
  const freePorts = ports.filter((p) => !linked("port", p.id));

  const swap = (i: number, j: number) => {
    const next = [...refs];
    [next[i], next[j]] = [next[j], next[i]];
    onChange(next);
  };

  const add = (value: string) => {
    const [kind, town] = value.split(":");
    onAdd({ kind: kind === "port" ? "port" : "town", town });
  };

  return (
    <div className="flex flex-col gap-1.5">
      {links.map((link, i) => {
        const note = shortText(link.short, side, link.kind);
        const money = link.money ? ` · ${formatNumber(Math.round(link.money.amount))} ${link.money.name.toLowerCase()}` : "";
        const theirs = theirsText(link.theirs, side);
        const underway = underwayText(link, side);
        const deal = dealText(link);
        return (
          <div key={`${link.kind}-${link.town.id}`} className="flex flex-col gap-0.5 rounded-sm border bg-card p-1.5">
            <div className="flex items-center justify-between gap-2">
              <span className="min-w-0 truncate font-semibold">
                <span className="mr-1.5 font-normal text-muted-foreground tabular-nums">{i + 1}.</span>
                {link.kind === "port" ? `Port of ${link.town.name}` : link.town.name}
                {!link.town.own && <span className="ml-1.5 font-normal text-muted-foreground">{link.town.kingdom}</span>}
              </span>
              {editable && (
                <span className="flex shrink-0 items-center">
                  <Button variant="ghost" size="icon-xs" disabled={i === 0} title="Higher priority" aria-label="Move up" onClick={() => swap(i, i - 1)}>
                    <ArrowUpIcon />
                  </Button>
                  <Button variant="ghost" size="icon-xs" disabled={i === links.length - 1} title="Lower priority" aria-label="Move down" onClick={() => swap(i, i + 1)}>
                    <ArrowDownIcon />
                  </Button>
                  <Button variant="ghost" size="icon-xs" title="Remove" aria-label="Remove" onClick={() => onChange(refs.filter((_, k) => k !== i))}>
                    <XIcon />
                  </Button>
                </span>
              )}
            </div>
            <p className="text-muted-foreground tabular-nums">
              {verb(side, link.kind)} {formatNumber(link.today)} today · {formatNumber(link.moved)} {period}
              {money}
            </p>
            <p className="text-muted-foreground">{routeText(link, side)}</p>
            {theirs && <p className="text-muted-foreground">{theirs}</p>}
            {underway && <p className="tabular-nums">{underway}</p>}
            {link.carted && (
              <div className="flex items-center justify-between gap-2">
                <span className="min-w-0 truncate text-muted-foreground tabular-nums">{deal || "no agreement yet"}</span>
                {editable && (
                  <Button variant="outline" size="xs" className="shrink-0 text-xs" onClick={() => onOpenAgreement(link)}>
                    Agreement…
                  </Button>
                )}
              </div>
            )}
            {note && (isProblem(link.short) ? <WarningText oneLine>{note}</WarningText> : <p className="truncate text-muted-foreground first-letter:uppercase">{note}</p>)}
          </div>
        );
      })}
      {editable && (freeTowns.length > 0 || freePorts.length > 0) && (
        <Select value="" onValueChange={add} onOpenChange={onEditing}>
          <SelectTrigger size="sm" className="w-full text-xs" aria-label={side === "import" ? "Import from" : "Export to"}>
            <SelectValue placeholder={side === "import" ? "+ Import from…" : "+ Export to…"} />
          </SelectTrigger>
          <SelectContent position="popper">
            {freeTowns.length > 0 && (
              <SelectGroup>
                <SelectLabel className="text-[10px]">Towns</SelectLabel>
                {freeTowns.map((t) => (
                  <SelectItem key={t.id} value={`town:${t.id}`} className="text-xs">
                    {t.name} · {t.kingdom}
                  </SelectItem>
                ))}
              </SelectGroup>
            )}
            {freePorts.length > 0 && (
              <SelectGroup>
                <SelectLabel className="text-[10px]">Ports</SelectLabel>
                {freePorts.map((p) => (
                  <SelectItem key={p.id} value={`port:${p.id}`} className="text-xs">
                    Port of {p.name}
                  </SelectItem>
                ))}
              </SelectGroup>
            )}
          </SelectContent>
        </Select>
      )}
    </div>
  );
};

export default TradeLinkList;
