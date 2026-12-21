import { useEffect, useState } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/parts/core/components/ui/dialog";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { AgreementMode, AgreementPlan, AgreementRequest, AgreementView } from "@/types";
import { formatDays, formatNumber } from "@/utils/format";
import { agreementAim, cartsText, keepTitle, stateText } from "@/utils/stock";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";
import WarningText from "../../level-1/WarningText/WarningText";

interface AgreementDialogProps {
  request: AgreementRequest | null;
  view: AgreementView | null;
  onSave: (plan: AgreementPlan) => void;
  onClose: () => void;
}

const DAILY_MAX = 1_000_000;
const SHARED = "shared";
const AUTO = "auto";
const FIXED = "fixed";

const kindTitle = (view: AgreementView): string => {
  switch (view.kind) {
    case "town":
      return `${view.from.name} sends it to ${view.to.name}`;
    case "portSale":
      return `${view.from.name} sells it through ${view.to.name}'s port`;
    case "portPurchase":
      return `${view.to.name} buys it at ${view.from.name}'s port`;
  }
};

const previewText = (view: AgreementView, mode: AgreementMode, intoBlock: number): string => {
  if (view.kind === "portSale") {
    if (mode.kind === "fixed") return `Sends ${formatNumber(Math.min(mode.daily, view.spare))} a day while the stock lasts.`;
    const aim = Math.min(view.spare, view.needADay + Math.ceil(view.spare / 30));
    return `Sends what ${view.from.name} makes beyond its use, plus a 30th of the stock it sells from: about ${formatNumber(aim)} a day now.`;
  }
  const target = view.targets[intoBlock] ?? 0;
  const hold = mode.kind === "auto" ? mode.hold : 100;
  const gap = Math.floor((target * hold) / 100) - view.held;
  const aim = agreementAim(mode, view.needADay, gap, view.taperDays);
  if (mode.kind === "fixed") return `Sends ${formatNumber(aim)} a day, whatever the stock.`;
  const band = Math.max(view.needADay, 1);
  if (gap > band) {
    const days = Math.ceil(gap / Math.max(aim - view.needADay, 1));
    return `Refilling: ${formatNumber(aim)} a day now, about ${formatDays(days)} to target, then about ${formatNumber(view.needADay)} a day to hold it.`;
  }
  if (gap < -band) return `Above target: ${formatNumber(aim)} a day until the stock comes down.`;
  return `Holding: about ${formatNumber(aim)} a day keeps the stock on target.`;
};

const AgreementDialog = ({ request, view, onSave, onClose }: AgreementDialogProps) => {

  const [mode, setMode] = useState<AgreementMode>({ kind: "auto", refill: 200, hold: 100 });
  const [intoBlock, setIntoBlock] = useState(0);
  const [fromPlace, setFromPlace] = useState(SHARED);

  useEffect(() => {
    if (!view || !request) return;
    setMode(view.mode);
    setIntoBlock(request.intoBlock ?? view.intoBlock ?? 0);
    const from = request.fromBlock !== undefined ? request.fromBlock : view.fromBlock;
    setFromPlace(from === null || from === undefined ? SHARED : String(from));
  }, [view, request]);

  const takes = view?.kind !== "portSale";
  const gives = view?.kind !== "portPurchase";
  const noBlock = takes && (view?.intoBlocks.length ?? 0) === 0;
  const auto = mode.kind === "auto" ? mode : { kind: "auto" as const, refill: view?.refillSpeeds[1] ?? 200, hold: view?.holdLevels[0] ?? 100 };
  const fixedDaily = mode.kind === "fixed" ? mode.daily : Math.max(view?.needADay ?? 1, 1);

  const changeMode = (kind: string) => setMode(kind === FIXED ? { kind: "fixed", daily: fixedDaily } : auto);

  const save = () => {
    if (!view || !request) return;
    onSave({
      resource: view.resource.id,
      kind: view.kind,
      from: view.from.id,
      to: view.to.id,
      intoBlock: takes ? intoBlock : null,
      fromBlock: gives && fromPlace !== SHARED ? Number(fromPlace) : null,
      mode,
    });
  };

  return (
    <Dialog open={request !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="text-xs sm:max-w-lg">
        {!view ? (
          <DialogHeader>
            <DialogTitle>Trade agreement</DialogTitle>
            <DialogDescription>Loading…</DialogDescription>
          </DialogHeader>
        ) : (
          <>
            <DialogHeader>
              <DialogTitle className="font-heading tracking-[0.1em] uppercase">{view.resource.name} agreement</DialogTitle>
              <DialogDescription>
                {kindTitle(view)}
                {view.roadDays !== null && ` · ${formatDays(view.roadDays)} each way`}
              </DialogDescription>
            </DialogHeader>

            <div className="flex flex-col gap-3">
              {takes && (
                <label className="flex flex-col gap-1">
                  <span className="text-muted-foreground">Into {view.to.name}'s stock</span>
                  {noBlock ? (
                    <WarningText>{view.to.name} has no stock block for {view.resource.name.toLowerCase()}. Add one first.</WarningText>
                  ) : (
                    <Select value={String(intoBlock)} onValueChange={(v) => setIntoBlock(Number(v))}>
                      <SelectTrigger size="sm" className="w-full text-xs">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent position="popper">
                        {view.intoBlocks.map((keep, i) => (
                          <SelectItem key={i} value={String(i)} className="text-xs">
                            {i + 1}. {keepTitle(keep)}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  )}
                </label>
              )}
              {gives && (
                <label className="flex flex-col gap-1">
                  <span className="text-muted-foreground">From {view.from.name}'s stock</span>
                  <Select value={fromPlace} onValueChange={setFromPlace}>
                    <SelectTrigger size="sm" className="w-full text-xs">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent position="popper">
                      {view.fromBlocks.map((keep, i) => (
                        <SelectItem key={i} value={String(i)} className="text-xs">
                          {i + 1}. {keepTitle(keep)}
                        </SelectItem>
                      ))}
                      <SelectItem value={SHARED} className="text-xs">
                        Shared stock
                      </SelectItem>
                    </SelectContent>
                  </Select>
                </label>
              )}

              <div className="flex flex-col gap-1">
                <span className="text-muted-foreground">
                  How much a day
                  {takes ? ` · ${view.to.name} needs ${formatNumber(view.needADay)} a day beyond what it makes` : ` · ${view.from.name} makes ${formatNumber(view.needADay)} a day beyond its use`}
                </span>
                <div className="flex flex-wrap items-center gap-2">
                  <Select value={mode.kind === "fixed" ? FIXED : AUTO} onValueChange={changeMode}>
                    <SelectTrigger size="sm" className="w-28 text-xs">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent position="popper">
                      <SelectItem value={AUTO} className="text-xs">
                        Auto
                      </SelectItem>
                      <SelectItem value={FIXED} className="text-xs">
                        Fixed amount
                      </SelectItem>
                    </SelectContent>
                  </Select>
                  {mode.kind === "auto" && takes && (
                    <>
                      <Select value={String(mode.refill)} onValueChange={(v) => setMode({ ...mode, refill: Number(v) })}>
                        <SelectTrigger size="sm" className="w-44 text-xs" aria-label="Refill speed">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent position="popper">
                          {view.refillSpeeds.map((speed) => (
                            <SelectItem key={speed} value={String(speed)} className="text-xs">
                              Refill at {speed / 100}× need
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                      <Select value={String(mode.hold)} onValueChange={(v) => setMode({ ...mode, hold: Number(v) })}>
                        <SelectTrigger size="sm" className="w-44 text-xs" aria-label="Hold level">
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent position="popper">
                          {view.holdLevels.map((level) => (
                            <SelectItem key={level} value={String(level)} className="text-xs">
                              Hold {level}% of target
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </>
                  )}
                  {mode.kind === "fixed" && <NumberStepper label="Daily amount" value={mode.daily} min={1} max={DAILY_MAX} step={100} onChange={(daily) => setMode({ kind: "fixed", daily })} />}
                </div>
                <p className="text-muted-foreground">
                  {mode.kind === "auto"
                    ? takes
                      ? `Auto follows ${view.to.name}'s need as it grows: faster while the stock block is short, then just enough to keep it on target.`
                      : "Auto sells off the surplus steadily."
                    : "A fixed amount doesn't follow the town as it grows."}
                </p>
                {!noBlock && <p className="tabular-nums">{previewText(view, mode, intoBlock)}</p>}
              </div>

              <div className="flex flex-col gap-1">
                <span className="text-muted-foreground">Carts, each carrying {formatNumber(view.capacity)} · added and retired automatically</span>
                {view.deal ? (
                  <p className="tabular-nums">
                    {cartsText(view.kind, view.deal.carts)} now, carrying up to {formatNumber(view.deal.carries)} a day · {stateText(view.deal.state)}
                  </p>
                ) : (
                  <p className="text-muted-foreground">Carts are fitted to the amount once the agreement is made.</p>
                )}
                {view.yards.map((yard) =>
                  !yard.hasYard ? (
                    <WarningText key={yard.town.id}>{yard.town.name} has no Carters' Yard, so it can't field carts.</WarningText>
                  ) : (
                    <p key={yard.town.id} className="text-muted-foreground tabular-nums">
                      {yard.town.name} fields {formatNumber(yard.carts)} · its carters: {formatNumber(yard.carters)} of {formatNumber(yard.cartersNeeded)} jobs filled
                    </p>
                  ),
                )}
              </div>
            </div>

            <DialogFooter>
              <Button variant="ghost" size="sm" onClick={onClose}>
                Cancel
              </Button>
              <Button size="sm" disabled={noBlock} onClick={save}>
                {view.exists ? "Update agreement" : "Make agreement"}
              </Button>
            </DialogFooter>
          </>
        )}
      </DialogContent>
    </Dialog>
  );
};

export default AgreementDialog;
