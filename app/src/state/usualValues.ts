// What is usual for this one car: a few values of the engine warm and
// idling, kept from every health check. A part that wears slowly moves them
// long before a fault code comes, and the car beside it says nothing about
// them. It tells what is different, not why.
import type { GarageUsual, UsualRow } from "../api";

// The first checks stay for good: against the last ones a slow drift would
// never show.
export const FIRST = 5;
export const MAX_USUAL = 20;
// Fewer say nothing about what is usual.
export const ENOUGH = 3;

// The same check again a moment later takes the place of the one before.
const AGAIN_MS = 15 * 60_000;

// Air conditioning, light and the weather move a value by this much anyway:
// percent points for the mixture, a share of the value for the air mass.
const LEAST: Record<number, (usual: number) => number> = {
  0x0c: () => 100,
  0x42: () => 0.5,
  0x07: () => 6,
  0x09: () => 6,
  0x10: (usual) => usual * 0.25,
};

export function withUsual(kept: readonly GarageUsual[] | undefined, rows: readonly UsualRow[], when: string): GarageUsual[] | null {
  if (rows.length === 0) return null;
  const values = Object.fromEntries(rows.map((r) => [String(r.pid), r.value]));
  const list = [...(kept ?? [])];
  const last = list.at(-1);
  if (last && Math.abs(Date.parse(when) - Date.parse(last.when)) < AGAIN_MS) list.pop();
  return shortened([...list, { when, values }]);
}

const shortened = (list: GarageUsual[]): GarageUsual[] =>
  list.length <= MAX_USUAL ? list : [...list.slice(0, FIRST), ...list.slice(FIRST - MAX_USUAL)];

// The checks of a car and of a backup together, each time once.
export function joinUsual(mine: readonly GarageUsual[] | undefined, more: readonly GarageUsual[] | undefined): GarageUsual[] {
  const byTime = new Map([...(more ?? []), ...(mine ?? [])].map((x) => [x.when, x]));
  return shortened([...byTime.values()].sort((a, b) => (a.when < b.when ? -1 : a.when > b.when ? 1 : 0)));
}

export interface UsualValue extends UsualRow {
  // The middle of the first checks; absent while there are too few of them.
  usual?: number;
  different: boolean;
}

/** The values of the check just finished, which is the last one kept, against
 *  the first ones of this car. */
export function compareUsual(kept: readonly GarageUsual[] | undefined, rows: readonly UsualRow[]): UsualValue[] {
  const before = (kept ?? []).slice(0, -1);
  return rows.map((row) => {
    const first = before
      .flatMap((x) => x.values[row.pid] ?? [])
      .slice(0, FIRST)
      .sort((a, b) => a - b);
    if (first.length < ENOUGH) return { ...row, different: false };
    const half = first.length >> 1;
    const usual = first.length % 2 ? first[half]! : (first[half - 1]! + first[half]!) / 2;
    // A value that scattered from the start needs more than that.
    const scatter = first.at(-1)! - first[0]!;
    const least = Math.max(LEAST[row.pid]?.(usual) ?? Infinity, scatter);
    return { ...row, usual, different: Math.abs(row.value - usual) > least };
  });
}
