// The component tests (mode 06) of a car over time: how far each measured
// value is away from its limit, and whether that shrinks from one test run to
// the next. The control unit only says "passed" until the day it fails.
// Stored are the limits once and one number per reading, a few kilobytes for
// a car with twenty readings of sixty tests.
import type { GarageLimitTest, GarageLimits, MonitorRow } from "../api";

// A car keeps its last twenty readings that brought something new.
export const MAX_READINGS = 20;

type Reading = Omit<GarageLimitTest, "values"> & { value: number | null };

// Misfire counters have a judgement of their own in the health check, and a
// test that has not run since clearing reports nothing but zeros. On a scale
// that starts below zero (temperatures at -40 °C) those are its lowest number.
// Limits equal to the value also mark a constant, which never moves. Some
// units keep the limits and send zero for every value of the monitor.
function toReading(row: MonitorRow, _: number, rows: MonitorRow[]): Reading | null {
  const component = Number.parseInt(row.id, 16);
  if (component >= 0xa1 && component <= 0xad) return null;
  if (row.hasMinimum && row.hasMaximum && row.minimum === row.value && row.maximum === row.value) return null;
  const part = rows.filter((x) => Number.parseInt(x.id, 16) === component);
  if (part.length > 1 && part.every((x) => x.value === 0)) return null;
  return {
    id: row.id,
    component: row.component,
    name: row.name,
    unit: row.unit,
    ...(row.hasMinimum ? { min: row.minimum } : {}),
    ...(row.hasMaximum ? { max: row.maximum } : {}),
    value: row.value,
  };
}

const sameLimits = (a: Omit<Reading, "value">, b: Omit<Reading, "value">) => a.unit === b.unit && a.min === b.min && a.max === b.max;

// One more reading behind the others. A test with other limits than before
// (new software, another unit) starts anew: its old values say nothing now.
function append(limits: GarageLimits, when: string, readings: Reading[]): GarageLimits {
  const count = limits.times.length;
  const left = new Map(readings.map((r) => [r.id, r]));
  const tests: GarageLimitTest[] = [];
  for (const test of limits.tests) {
    const now = left.get(test.id);
    left.delete(test.id);
    if (!now) tests.push({ ...test, values: [...test.values, null] });
    else {
      const { value, ...rest } = now;
      tests.push({ ...rest, values: [...(sameLimits(test, now) ? test.values : test.values.map(() => null)), value] });
    }
  }
  for (const { value, ...rest } of left.values()) tests.push({ ...rest, values: [...Array<null>(count).fill(null), value] });
  return {
    times: [...limits.times, when].slice(-MAX_READINGS),
    tests: tests.map((x) => ({ ...x, values: x.values.slice(-MAX_READINGS) })).filter((x) => x.values.some((v) => v !== null)),
  };
}

const EMPTY: GarageLimits = { times: [], tests: [] };

// The control unit repeats its last results until the tests run again; only
// a reading that differs is worth a place. One that brought only some of the
// tests, because the rest got lost, is no news either: it would push an old
// reading out, and the next whole one another.
function nothingNew(limits: GarageLimits, readings: Reading[]): boolean {
  const last = (x: GarageLimitTest) => x.values.filter((v) => v !== null).at(-1);
  return readings.every((r) => limits.tests.some((x) => x.id === r.id && sameLimits(x, r) && last(x) === r.value));
}

// The stored readings with a new one, null when it brings nothing new.
export function withReading(limits: GarageLimits | undefined, rows: MonitorRow[], when: string): GarageLimits | null {
  const before = limits ?? EMPTY;
  const readings = rows.map(toReading).filter((r) => r !== null);
  return readings.length === 0 || nothingNew(before, readings) ? null : append(before, when, readings);
}

// The readings of a car and of a backup together, each time once.
export function joinLimits(mine: GarageLimits | undefined, more: GarageLimits | undefined): GarageLimits | undefined {
  if (!mine || !more) return mine ?? more;
  const columns = new Map<string, Reading[]>();
  for (const limits of [more, mine]) {
    limits.times.forEach((when, i) =>
      columns.set(
        when,
        limits.tests.flatMap(({ values, ...rest }) => (values[i] == null ? [] : [{ ...rest, value: values[i] }])),
      ),
    );
  }
  return [...columns.keys()].sort().reduce((all, when) => append(all, when, columns.get(when)!), EMPTY);
}

// The headroom to the nearer limit: 1 far away, 0 at the limit, negative
// beyond it. Measured against the limit itself, or against half the window
// where two limits stand close together. A limit of zero only means "none".
export function headroom(test: Pick<GarageLimitTest, "min" | "max">, value: number): number | null {
  const min = test.min || null;
  const max = test.max || null;
  const half = min !== null && max !== null && max > min ? (max - min) / 2 : Infinity;
  const shares: number[] = [];
  if (max !== null) shares.push((max - value) / Math.min(Math.abs(max), half));
  if (min !== null) shares.push((value - min) / Math.min(Math.abs(min), half));
  return shares.length > 0 ? Math.min(1, ...shares) : null;
}

export interface LimitTrend {
  test: GarageLimitTest;
  // The different results of the test, oldest first, with their headroom.
  results: { when: string; value: number; room: number | null }[];
  failed: boolean;
  // Closer to the limit with every one of the last runs.
  shrinking: boolean;
}

// Three runs in a row, together a tenth of the way and less than half left:
// below that it is the usual scatter from drive to drive.
const RUNS = 3;
const DROP = 0.1;
const LEFT = 0.5;

function trendOf(limits: GarageLimits, test: GarageLimitTest): LimitTrend {
  const results: LimitTrend["results"] = [];
  test.values.forEach((value, i) => {
    if (value === null || value === results.at(-1)?.value) return;
    results.push({ when: limits.times[i] ?? "", value, room: headroom(test, value) });
  });
  const rooms = results.map((r) => r.room);
  const last = rooms.at(-1) ?? null;
  let runs = 1;
  while (runs < rooms.length && rooms.at(-runs)! < rooms.at(-runs - 1)!) runs++;
  const value = results.at(-1)?.value ?? 0;
  const failed = (test.max !== undefined && value > test.max) || (test.min !== undefined && value < test.min);
  return {
    test,
    results,
    failed,
    shrinking: !failed && last !== null && runs >= RUNS && last < LEFT && rooms.at(-runs)! - last >= DROP,
  };
}

// Every test with its results: failed ones first, then those that shrink,
// then by how little room is left.
export function limitTrends(limits: GarageLimits | undefined): LimitTrend[] {
  if (!limits) return [];
  const rank = (x: LimitTrend) => (x.failed ? 0 : x.shrinking ? 1 : 2);
  const room = (x: LimitTrend) => x.results.at(-1)?.room ?? 2;
  return limits.tests.map((test) => trendOf(limits, test)).sort((a, b) => rank(a) - rank(b) || room(a) - room(b));
}
