// Mirrors `sim::view` (Rust). Keep in sync by hand for now.

export type Point = [number, number];

/** A point on a river: x, y and the river's full width there, in map units. */
export type RiverPoint = [number, number, number];

export interface Polygon {
  outer: Point[];
  holes?: Point[][];
}

/** A terrain type from `assets/map/terrains.ron`. */
export interface TerrainView {
  id: string;
  name: string;
}

export interface LandView {
  id: string;
  name: string;
  terrain: TerrainView;
  territory: Polygon[];
  settlementId: string | null;
  /** The kingdom holding this land; null when unclaimed. */
  kingdom: KingdomRefView | null;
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

/** A river (`rivers.ron`). `points` runs from its source to its mouth. */
export interface RiverView {
  id: string;
  name: string;
  points: RiverPoint[];
}

/** A mountain (`mountains.ron`): `position` is the middle of its foot; the peak is `height` above it. */
export interface MountainView {
  position: Point;
  width: number;
  height: number;
}

export interface MapView {
  lands: LandView[];
  settlements: SettlementView[];
  roads: RoadView[];
  rivers: RiverView[];
  /** Back to front: draw them in this order. */
  mountains: MountainView[];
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
