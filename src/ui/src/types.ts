// Mirrors `sim::view` (Rust). Keep in sync by hand for now.

export type Point = [number, number];

export interface Polygon {
  outer: Point[];
  holes?: Point[][];
}

export type LandTerrain = "Plains" | "Farmlands" | "Hills" | "Mountains" | "Forest" | "Marsh";
export type SettlementKind = "Castle" | "City" | "Temple";

export interface LandView {
  id: string;
  name: string;
  terrain: LandTerrain;
  territory: Polygon[];
  settlementId: string | null;
}

export interface SettlementView {
  id: string;
  name: string;
  kind: SettlementKind;
  landId: string;
  position: Point;
}

export interface MapView {
  lands: LandView[];
  settlements: SettlementView[];
}
