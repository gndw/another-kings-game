import { CastleIcon, CrownIcon, HandshakeIcon, LandPlotIcon, MapIcon, type LucideIcon } from "lucide-react";

/**
 * The screens the left sidebar can switch between, top to bottom.
 * To add one (kingdoms, resources, guilds…): add its id and a row here,
 * then render its container in `MainContainer`'s `renderScreen`.
 */
export type ScreenId = "map" | "kingdoms" | "lands" | "settlements" | "trade";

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
  { id: "trade", label: "Trade", icon: HandshakeIcon },
];

export const DEFAULT_SCREEN: ScreenId = "map";
