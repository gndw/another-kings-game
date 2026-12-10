import { Badge } from "@/parts/core/components/ui/badge";
import type { TerrainView } from "@/types";

interface TerrainTagProps {
  terrain: TerrainView;
}

const TerrainTag = ({ terrain }: TerrainTagProps) => {

  return (
    <Badge variant="outline" className="h-6 gap-2 px-2.5 text-xs text-card-foreground">
      <span
        className="size-3 rounded-[2px] border border-foreground/40"
        style={{ background: terrain.color }}
      />
      {terrain.name}
    </Badge>
  );
};

export default TerrainTag;
