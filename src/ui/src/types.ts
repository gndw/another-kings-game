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
}

export interface MapView {
  lands: LandView[];
  settlements: SettlementView[];
}

/** A row of the Lands screen (`get_lands`). */
export interface LandRowView {
  id: string;
  name: string;
  terrain: TerrainView;
  settlementId: string | null;
  settlementName: string | null;
}

/** A row of the Settlements screen (`get_settlements`). */
export interface SettlementRowView {
  id: string;
  name: string;
  landId: string;
  landName: string;
  landTerrain: TerrainView;
}
