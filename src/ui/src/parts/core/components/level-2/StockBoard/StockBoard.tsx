import { ArrowDownIcon, ArrowUpIcon, XIcon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/parts/core/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/parts/core/components/ui/select";
import type { AgreementRequest, StockBlockPlan, StockPlan, TownStockView, TradeLinkRef, TradeLinkView } from "@/types";
import { formatChange, formatNumber } from "@/utils/format";
import { exportedTowns, importedTowns, keepTitle, moveUse } from "@/utils/stock";
import FlowList from "../../level-1/FlowList/FlowList";
import LocalUseList from "../../level-1/LocalUseList/LocalUseList";
import NumberStepper from "../../level-1/NumberStepper/NumberStepper";
import PendingLinks from "../../level-1/PendingLinks/PendingLinks";
import StockSegment from "../../level-1/StockSegment/StockSegment";
import TradeLinkList from "../../level-1/TradeLinkList/TradeLinkList";
import WarningText from "../../level-1/WarningText/WarningText";

interface StockBoardProps {
  view: TownStockView;
  period: string;
  barHeight?: number;
  editable: boolean;
  onChangePlan: (plan: StockPlan) => void;
  onOpenAgreement: (request: AgreementRequest) => void;
  onEditing?: (isEditing: boolean) => void;
}

const AMOUNT_STEP = 1000;
const AMOUNT_MAX = 100_000_000;

const Row = ({ left, center, right, height }: { left?: ReactNode; center: ReactNode; right?: ReactNode; height: number }) => (
  <>
    <div className="min-w-0">{left}</div>
    <div className="min-w-0" style={{ minHeight: height }}>
      {center}
    </div>
    <div className="min-w-0">{right}</div>
  </>
);

const StockBoard = ({ view, period, barHeight = 640, editable, onChangePlan, onOpenAgreement, onEditing }: StockBoardProps) => {

  const plan = view.plan;
  const sizes = view.blocks.map((b) => b.size);
  const taken = sizes.reduce((a, b) => a + b, 0) + view.shared + view.others;
  const free = view.capacity - taken;
  const scale = barHeight / Math.max(view.capacity, taken, 1);
  const height = (amount: number, least: number) => Math.max(least, Math.round(amount * scale));

  const withBlocks = (blocks: StockBlockPlan[]) => onChangePlan({ ...plan, blocks });
  const setBlock = (i: number, block: StockBlockPlan) => withBlocks(plan.blocks.map((b, k) => (k === i ? block : b)));
  const moveBlock = (i: number, j: number) => {
    const next = [...plan.blocks];
    [next[i], next[j]] = [next[j], next[i]];
    withBlocks(next);
  };
  const addBlock = (kind: string) =>
    withBlocks([...plan.blocks, { keep: kind === "days" ? { kind: "days", days: 30 } : { kind: "amount", amount: 10_000 }, imports: [], exports: [], uses: [] }]);

  const comingIn = view.made + view.imported;
  const goingOut = view.used + view.spoiled + view.exported;
  const request = (link: TradeLinkRef, import_: boolean, place: { intoBlock?: number; fromBlock?: number | null }): AgreementRequest | null => {
    const here = view.id;
    if (link.kind === "port" && link.town === here) return null;
    const kind = link.kind === "town" ? "town" : import_ ? "portPurchase" : "portSale";
    const [from, to] = import_ ? [link.town, here] : [here, link.town];
    return { resource: view.resource.id, kind, from, to, ...place };
  };
  const addImport = (i: number, link: TradeLinkRef) => {
    const r = request(link, true, { intoBlock: i });
    if (r) onOpenAgreement(r);
    else setBlock(i, { ...plan.blocks[i], imports: [...plan.blocks[i].imports, link] });
  };
  const addExport = (i: number | null, link: TradeLinkRef) => {
    const r = request(link, false, { fromBlock: i });
    if (r) onOpenAgreement(r);
    else if (i === null) onChangePlan({ ...plan, shared: [...plan.shared, link] });
    else setBlock(i, { ...plan.blocks[i], exports: [...plan.blocks[i].exports, link] });
  };
  const openLink = (link: TradeLinkView, import_: boolean) => {
    const r = request({ kind: link.kind, town: link.town.id }, import_, {});
    if (r) onOpenAgreement(r);
  };
  const imported = importedTowns(plan);
  const exported = exportedTowns(plan);
  const exportBlocked = (own: TradeLinkRef[]) => [...imported, ...exported.filter((t) => !own.some((l) => l.kind === "town" && l.town === t))];
  const blockLabel = (i: number) => `${i + 1}. ${keepTitle(plan.blocks[i].keep)}`;
  const useTargets = [...plan.blocks.map((_, i) => ({ value: String(i), label: `From ${blockLabel(i)}` })), { value: "shared", label: "From shared stock" }];
  const usesAt = (uses: TownStockView["sharedUses"], here: string) =>
    uses.length > 0 && (
      <LocalUseList
        uses={uses}
        here={here}
        targets={useTargets}
        period={period}
        editable={editable}
        onMove={(local, target) => onChangePlan(moveUse(plan, local, target))}
        onEditing={onEditing}
      />
    );

  const takeOffer = (town: string, target: string) => {
    const i = Number(target);
    setBlock(i, { ...plan.blocks[i], imports: [...plan.blocks[i].imports, { kind: "town", town }] });
  };
  const answerAsk = (town: string, target: string) => {
    const link: TradeLinkRef = { kind: "town", town };
    if (target === "shared") onChangePlan({ ...plan, shared: [...plan.shared, link] });
    else {
      const i = Number(target);
      setBlock(i, { ...plan.blocks[i], exports: [...plan.blocks[i].exports, link] });
    }
  };

  return (
    <div className="flex flex-col gap-3">
      {free < 0 && <WarningText>The blocks and goods need {formatNumber(-free)} more room than the storehouse has.</WarningText>}
      <div className="grid grid-cols-[minmax(0,1fr)_minmax(200px,260px)_minmax(0,1fr)] gap-x-4 gap-y-1.5">
        <h3 className="font-heading text-[10px] tracking-[0.2em] text-muted-foreground uppercase">Coming in</h3>
        <h3 className="font-heading text-[10px] tracking-[0.2em] text-muted-foreground uppercase">Storehouse · {formatNumber(view.capacity)}</h3>
        <h3 className="font-heading text-[10px] tracking-[0.2em] text-muted-foreground uppercase">Going out</h3>

        <Row
          height={0}
          left={<FlowList title="Made here" lines={view.sources} period={period} empty="Nothing here makes it." />}
          center={<p className="text-[11px] leading-snug text-muted-foreground">What the town makes goes into the storehouse first, then imports.</p>}
          right={<p className="text-[11px] leading-snug text-muted-foreground">Households and buildings take from the stock they sit beside, and never from the blocks above it.</p>}
        />

        <Row
          height={0}
          left={
            <PendingLinks
              title="Offered to us"
              towns={view.offers}
              targets={plan.blocks.map((_, i) => ({ value: String(i), label: `Into ${blockLabel(i)}` }))}
              placeholder="Take it into…"
              emptyTargets="Add a block to take it into."
              editable={editable}
              onPick={takeOffer}
              onEditing={onEditing}
            />
          }
          center={null}
          right={
            <PendingLinks
              title="Asked of us"
              towns={view.asks}
              targets={[{ value: "shared", label: "From shared stock" }, ...plan.blocks.map((_, i) => ({ value: String(i), label: `From ${blockLabel(i)}` }))]}
              placeholder="Send it from…"
              emptyTargets=""
              editable={editable}
              onPick={answerAsk}
              onEditing={onEditing}
            />
          }
        />

        {view.blocks.map((block, i) => {
          const own = plan.blocks[i];
          if (!own) return null;
          return (
            <Row
              key={`block-${i}`}
              height={height(block.size, 96)}
              left={
                <TradeLinkList
                  side="import"
                  links={block.imports}
                  towns={view.towns}
                  ports={view.ports}
                  blocked={exported}
                  period={period}
                  editable={editable}
                  onChange={(imports) => setBlock(i, { ...own, imports })}
                  onAdd={(link) => addImport(i, link)}
                  onOpenAgreement={(link) => openLink(link, true)}
                  onEditing={onEditing}
                />
              }
              center={
                <StockSegment
                  title={blockLabel(i)}
                  detail={`${formatNumber(block.fill)} of ${formatNumber(block.size)}${block.ordered > 0 ? ` · ${formatNumber(block.ordered)} ordered` : ""}`}
                  tone="block"
                  fill={block.size > 0 ? block.fill / block.size : 0}
                >
                  {editable && (
                    <div className="flex flex-wrap items-center gap-1">
                      {own.keep.kind === "days" ? (
                        <NumberStepper label="Reserve days" value={own.keep.days} min={1} max={view.maxDays} unit="days" onChange={(days) => setBlock(i, { ...own, keep: { kind: "days", days } })} onEditing={onEditing} />
                      ) : (
                        <NumberStepper label="Dedicated amount" value={own.keep.amount} min={AMOUNT_STEP} max={AMOUNT_MAX} step={AMOUNT_STEP} onChange={(amount) => setBlock(i, { ...own, keep: { kind: "amount", amount } })} onEditing={onEditing} />
                      )}
                      <Button variant="ghost" size="icon-xs" disabled={i === 0} title="Higher priority" aria-label="Move block up" onClick={() => moveBlock(i, i - 1)}>
                        <ArrowUpIcon />
                      </Button>
                      <Button variant="ghost" size="icon-xs" disabled={i === plan.blocks.length - 1} title="Lower priority" aria-label="Move block down" onClick={() => moveBlock(i, i + 1)}>
                        <ArrowDownIcon />
                      </Button>
                      <Button variant="ghost" size="icon-xs" title="Remove block" aria-label="Remove block" onClick={() => withBlocks(plan.blocks.filter((_, k) => k !== i))}>
                        <XIcon />
                      </Button>
                    </div>
                  )}
                </StockSegment>
              }
              right={
                <div className="flex flex-col gap-1.5">
                  {usesAt(block.uses, String(i))}
                  <TradeLinkList
                    side="export"
                    links={block.exports}
                    towns={view.towns}
                    ports={view.ports}
                    blocked={exportBlocked(own.exports)}
                    period={period}
                    editable={editable}
                    onChange={(exports) => setBlock(i, { ...own, exports })}
                    onAdd={(link) => addExport(i, link)}
                    onOpenAgreement={(link) => openLink(link, false)}
                    onEditing={onEditing}
                  />
                </div>
              }
            />
          );
        })}

        {editable && (
          <Row
            height={0}
            center={
              <Select value="" onValueChange={addBlock} onOpenChange={onEditing}>
                <SelectTrigger size="sm" className="w-full text-xs" aria-label="Add a stock block">
                  <SelectValue placeholder="+ Add a stock block…" />
                </SelectTrigger>
                <SelectContent position="popper">
                  <SelectItem value="days" className="text-xs">Reserve days of what the town uses</SelectItem>
                  <SelectItem value="amount" className="text-xs">Dedicated amount</SelectItem>
                </SelectContent>
              </Select>
            }
          />
        )}

        <Row
          height={height(view.shared, 72)}
          left={<p className="text-[11px] leading-snug text-muted-foreground">Imports fill the blocks above, top first. What is held beyond them is shared stock.</p>}
          center={<StockSegment title="Shared stock" detail={formatNumber(view.shared)} tone="shared" fill={view.shared > 0 ? 1 : 0} />}
          right={
            <div className="flex flex-col gap-1.5">
              {usesAt(view.sharedUses, "shared")}
              <TradeLinkList
                side="export"
                links={view.sharedExports}
                towns={view.towns}
                ports={view.ports}
                blocked={exportBlocked(plan.shared)}
                period={period}
                editable={editable}
                onChange={(shared) => onChangePlan({ ...plan, shared })}
                onAdd={(link) => addExport(null, link)}
                onOpenAgreement={(link) => openLink(link, false)}
                onEditing={onEditing}
              />
            </div>
          }
        />
        <Row height={height(view.others, 36)} center={<StockSegment title="Other goods" detail={formatNumber(view.others)} tone="others" fill={0} />} />
        <Row height={height(Math.max(0, free), 36)} center={<StockSegment title="Free room" detail={formatNumber(Math.max(0, free))} tone="free" fill={0} />} />

        <Row
          height={0}
          left={
            <p className="text-muted-foreground tabular-nums">
              In {formatNumber(comingIn)} {period}: made {formatNumber(view.made)}, imported {formatNumber(view.imported)}
            </p>
          }
          center={
            <p className={`font-semibold tabular-nums ${comingIn - goingOut < 0 ? "text-loss" : comingIn - goingOut > 0 ? "text-gain" : ""}`}>
              Net {formatChange(comingIn - goingOut)} {period}
            </p>
          }
          right={
            <p className="text-muted-foreground tabular-nums">
              Out {formatNumber(goingOut)} {period}: used {formatNumber(view.used)}, spoiled {formatNumber(view.spoiled)}, exported {formatNumber(view.exported)}
            </p>
          }
        />
      </div>
    </div>
  );
};

export default StockBoard;
