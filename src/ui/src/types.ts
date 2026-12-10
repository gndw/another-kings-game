// Mirrors `sim::view` (Rust). Keep in sync by hand for now.

export type Point = [number, number];

export interface Polygon {
  outer: Point[];
  holes?: Point[][];
}

/** A terrain type from `assets/map/terrains.ron`. `color` is the land's map fill (`#rrggbb`). */
export interface TerrainView {
  id: string;
  name: string;
  color: string;
}

export interface LandView {
  id: string;
  name: string;
  terrain: TerrainView;
  territory: Polygon[];
  settlementId: string | null;
}

export interface SettlementView {
  id: string;
  name: string;
  landId: string;
  position: Point;
  /** Capitals get the full marker on the map; other settlements a small dot. */
  isCapital: boolean;
}

/** A road between two settlements (`roads.ron`). `points` runs from one settlement, through any bends, to the other. */
export interface RoadView {
  id: string;
  settlementIds: [string, string];
  points: Point[];
}

export interface MapView {
  lands: LandView[];
  settlements: SettlementView[];
  roads: RoadView[];
}

/** A short reference to a kingdom, embedded wherever a holder is shown. */
export interface KingdomRefView {
  id: string;
  name: string;
}

/** A row of the Lands screen (`get_lands`). */
export interface LandRowView {
  id: string;
  name: string;
  terrain: TerrainView;
  settlementId: string | null;
  settlementName: string | null;
  /** The kingdom holding this land; null when unclaimed. */
  kingdom: KingdomRefView | null;
}

/** A row of the Settlements screen (`get_settlements`). */
export interface SettlementRowView {
  id: string;
  name: string;
  landId: string;
  landName: string;
  landTerrain: TerrainView;
  /** The kingdom holding this settlement; null when unclaimed. */
  kingdom: KingdomRefView | null;
  isCapital: boolean;
}

/** A row of the Kingdoms screen (`get_kingdoms`). */
export interface KingdomRowView {
  id: string;
  name: string;
  capitalId: string;
  capitalName: string;
  landCount: number;
  settlementCount: number;
}
