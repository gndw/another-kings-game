import { CastleIcon, CrownIcon, HandshakeIcon, LandPlotIcon, MapIcon, PackageIcon, type LucideIcon } from "lucide-react";

export type ScreenId = "map" | "kingdoms" | "lands" | "settlements" | "resources" | "trade";

export interface ScreenOption {
  id: ScreenId;
  label: string;
  icon: LucideIcon;
}

export const SCREENS: ScreenOption[] = [
  { id: "map", label: "Map", icon: MapIcon },
  { id: "kingdoms", label: "Kingdoms", icon: CrownIcon },
  { id: "lands", label: "Lands", icon: LandPlotIcon },
  { id: "settlements", label: "Settlements", icon: CastleIcon },
  { id: "resources", label: "Resources", icon: PackageIcon },
  { id: "trade", label: "Trade", icon: HandshakeIcon },
];

export const DEFAULT_SCREEN: ScreenId = "map";
