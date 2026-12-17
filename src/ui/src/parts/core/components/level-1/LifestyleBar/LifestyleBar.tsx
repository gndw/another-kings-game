import type { HouseholdLifestyleView } from "@/types";
import { formatNumber } from "@/utils/format";
import HoverInfo from "@/parts/core/components/level-1/HoverInfo/HoverInfo";

interface LifestyleBarProps {
  lifestyles: HouseholdLifestyleView[];
}

const LifestyleBar = ({ lifestyles }: LifestyleBarProps) => {

  const summary = lifestyles.map((l) => `${formatNumber(l.count)} ${l.name.toLowerCase()}`).join(" · ");

  return (
    <HoverInfo text={summary}>
      <div className="flex h-2 w-full overflow-hidden rounded-sm bg-muted" role="img" aria-label={summary}>
        {lifestyles.map((l) => <div key={l.id} style={{ flexGrow: l.count, flexBasis: 0, backgroundColor: l.color }} />)}
      </div>
    </HoverInfo>
  );
};

export default LifestyleBar;
