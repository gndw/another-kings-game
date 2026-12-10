import { MapIcon, type LucideIcon } from "lucide-react";

/**
 * The screens the left sidebar can switch between, top to bottom.
 * To add one (kingdoms, resources, guilds…): add its id and a row here,
 * then render its container in `MainContainer`'s `renderScreen`.
 */
export type ScreenId = "map";

export interface ScreenOption {
  id: ScreenId;
  label: string;
  icon: LucideIcon;
}

export const SCREENS: ScreenOption[] = [
  { id: "map", label: "Map", icon: MapIcon },
];

export const DEFAULT_SCREEN: ScreenId = "map";
