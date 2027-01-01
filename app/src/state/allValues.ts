// Every value of the connected car, for the page that shows them all: what
// is on it, in which order, and what of it the car is asked for.
import type { BoardValue } from "../pages/board/values";
import { createStore } from "../lib/store";
import { isCarSettingKey } from "./carSettings";
import { carCanHave, isDerivedKey } from "./derivedValues";

// Whether the page fills the screen. The start page opens it that way.
export const allValues = createStore<{ full: boolean }>({ full: false });

// The ones most people look for stand on top.
const FIRST = [0x0c, 0x0d, 0x05, 0x04, 0x42, 0x0f, 0x5c, 0x2f, 0x0b, 0x10, 0x11, 0x49, 0x06, 0x07, 0x14, 0x15, 0x24, 0x34];

// A control unit the car does not have costs a timeout per value, so of the
// manufacturer values only a few that never came are asked at a time.
export const UNTRIED = 6;

/** What the worker says about a missing value: its PID, or its key. */
export const askedBy = (v: BoardValue): number => v.pid ?? v.key;

export interface ValueSection {
  // Empty for the standard values.
  title: string;
  note?: string;
  values: BoardValue[];
}

/** The values to show. Without a list of the car there are no standard ones:
 *  asking for all would take minutes on an old car. `missing` are those it
 *  did not deliver. */
export function sectionsOf(values: Iterable<BoardValue>, supported: readonly number[], forCar: ReadonlySet<string>, missing: ReadonlySet<number>): ValueSection[] {
  const has = new Set(supported);
  const standard: ValueSection = { title: "", values: [] };
  const others = new Map<string, ValueSection>();
  for (const v of values) {
    // What was entered in the garage is not read from the car.
    if (v.off || v.twin || isCarSettingKey(v.key) || missing.has(askedBy(v))) continue;
    if (v.pid !== undefined) {
      if (has.has(v.pid)) standard.values.push(v);
      continue;
    }
    if (isDerivedKey(v.key) && !carCanHave(v.key, has)) continue;
    const [kind, pack] = v.ref.split("|");
    if (kind === "pack" && !forCar.has(pack!)) continue;
    let section = others.get(v.group);
    if (!section) others.set(v.group, (section = { title: v.group, note: v.note, values: [] }));
    section.values.push(v);
  }
  const place = (v: BoardValue) => {
    const at = FIRST.indexOf(v.pid!);
    return at < 0 ? FIRST.length : at;
  };
  standard.values.sort((a, b) => place(a) - place(b));
  return [standard, ...others.values()].filter((s) => s.values.length > 0);
}

/** One answer can carry several values, such as both coolant sensors, and a
 *  car rarely has all of them: the ones that came, before that the first. */
export function withoutEmptyParts(sections: readonly ValueSection[], came: (key: number) => boolean): ValueSection[] {
  return sections.map((s) => {
    if (s.title) return s;
    const parts = new Map<number, BoardValue[]>();
    for (const v of s.values) parts.set(v.pid!, [...(parts.get(v.pid!) ?? []), v]);
    const shown = new Set<BoardValue>();
    for (const list of parts.values()) {
      const there = list.filter((v) => came(v.key));
      for (const v of there.length > 0 ? there : list.slice(0, 1)) shown.add(v);
    }
    return { ...s, values: s.values.filter((v) => shown.has(v)) };
  });
}

/** What to ask for the values on screen. */
export function askFor(onScreen: readonly BoardValue[], came: (key: number) => boolean): { pids: number[]; custom: number[] } {
  const pids = new Set<number>();
  const custom: number[] = [];
  let untried = 0;
  for (const v of onScreen) {
    if (v.pid !== undefined) pids.add(v.pid);
    else if (came(v.key) || ++untried <= UNTRIED) custom.push(v.key);
  }
  return { pids: [...pids], custom };
}
