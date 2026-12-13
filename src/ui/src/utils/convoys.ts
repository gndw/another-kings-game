import type { ConvoyView, RoadView } from "@/types";
import { roadPoint } from "./geometry";

/** Where one or more convoys are on the map: those at the same spot, going the same way, are drawn as one. */
export interface ConvoyMark {
  key: string;
  x: number;
  y: number;
  /** Whether any of them carries goods. */
  isLoaded: boolean;
  /** Whether they go left across the map. */
  isWestward: boolean;
}

/** How far to the side of the road carts are drawn, in map units, so that those coming and going pass each other. */
const ROAD_SIDE = 6;

export const convoyMarks = (convoys: ConvoyView[], roads: RoadView[]): ConvoyMark[] => {
  const marks = new Map<string, ConvoyMark>();
  for (const c of convoys) {
    const road = roads.find((r) => r.id === c.roadId);
    // At the ends of a road they are in town, under its marker.
    if (!road || c.position <= 0 || c.position >= 1) continue;
    const key = `${c.roadId} ${c.position.toFixed(3)} ${c.isForwards}`;
    const there = marks.get(key);
    if (there) {
      there.isLoaded ||= c.isLoaded;
      continue;
    }
    const { point: [x, y], direction: [dx, dy] } = roadPoint(road.points, c.position);
    const side = c.isForwards ? ROAD_SIDE : -ROAD_SIDE;
    marks.set(key, { key, x: x - dy * side, y: y + dx * side, isLoaded: c.isLoaded, isWestward: dx < 0 === c.isForwards });
  }
  return [...marks.values()];
};

/** Goods on the road to or from a town: of one kind, the same way, to or from the same town. */
export interface Traffic {
  key: string;
  isArriving: boolean;
  /** The name of the town at the other end. */
  town: string;
  good: string;
  goodId: string;
  amount: number;
  /** Days until the first of them arrive; 0 if some wait to be unloaded. */
  days: number;
  /** Whether they are to be sold overseas. */
  isExport: boolean;
}

/** What is on its way to a town and away from it, what arrives first at the top. */
export const roadTraffic = (convoys: ConvoyView[], settlementId: string): Traffic[] => {
  const rows = new Map<string, Traffic>();
  for (const c of convoys.filter((c) => c.amount > 0)) {
    const [from, to] = c.isFetching ? [c.to, c.home] : [c.home, c.to];
    if (from.id !== settlementId && to.id !== settlementId) continue;
    const isArriving = to.id === settlementId;
    const key = `${isArriving} ${isArriving ? from.id : to.id} ${c.resource.id} ${c.isExport}`;
    const row = rows.get(key);
    if (row) {
      row.amount += c.amount;
      row.days = Math.min(row.days, c.arrivesIn);
    } else {
      const town = isArriving ? from.name : to.name;
      rows.set(key, { key, isArriving, town, good: c.resource.name, goodId: c.resource.id, amount: c.amount, days: c.arrivesIn, isExport: c.isExport });
    }
  }
  return [...rows.values()].sort((a, b) => Number(b.isArriving) - Number(a.isArriving) || a.days - b.days);
};
