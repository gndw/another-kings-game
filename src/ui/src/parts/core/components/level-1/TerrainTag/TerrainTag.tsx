import { Badge } from "@/parts/core/components/ui/badge";
import { TERRAIN_COLOR } from "@/constants/terrain";
import type { LandTerrain } from "@/types";

interface TerrainTagProps {
  terrain: LandTerrain;
}

const TerrainTag = ({ terrain }: TerrainTagProps) => {

  return (
    <Badge variant="outline" className="h-6 gap-2 px-2.5 text-xs text-card-foreground">
      <span
        className="size-3 rounded-[2px] border border-foreground/40"
        style={{ background: TERRAIN_COLOR[terrain] }}
      />
      {terrain}
    </Badge>
  );
};

export default TerrainTag;
