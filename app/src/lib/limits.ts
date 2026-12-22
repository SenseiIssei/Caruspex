// The user's own limits for live values: when a reading leaves them, when it
// is back, and how often to remind in between.
export interface Limit {
  low?: number;
  high?: number;
}

export type Side = "low" | "high";

// start: just left the limits, again: still outside after a while.
export type LimitEvent = { kind: "start" | "again"; side: Side; limit: number } | null;

// One odd answer on a noisy line is no alarm: this many in a row are.
const READINGS_NEEDED = 2;
// While the value stays outside, the tone comes back this often.
export const REPEAT_MS = 15_000;
// A value counts as back only this far inside the limit (share of the
// limit), otherwise one that hovers around it would beep all the time.
const BACK_SHARE = 0.02;

interface State {
  side: Side | null;
  readings: number;
  told: number;
}

export function outside(value: number, limit: Limit): Side | null {
  if (limit.low !== undefined && value < limit.low) return "low";
  if (limit.high !== undefined && value > limit.high) return "high";
  return null;
}

function isBack(value: number, limit: Limit, side: Side): boolean {
  const at = side === "low" ? limit.low : limit.high;
  if (at === undefined) return true;
  // With both limits close together the gap must still fit between them.
  const span = limit.low !== undefined && limit.high !== undefined ? (limit.high - limit.low) / 4 : Infinity;
  const gap = Math.min(Math.abs(at) * BACK_SHARE, span);
  return side === "low" ? value >= at + gap : value <= at - gap;
}

export class LimitWatch {
  private states = new Map<number, State>();

  check(key: number, value: number, limit: Limit, now: number): LimitEvent {
    if (!Number.isFinite(value)) return null;
    let s = this.states.get(key);
    const side = outside(value, limit);
    if (!s) {
      if (!side) return null;
      s = { side: null, readings: 0, told: 0 };
      this.states.set(key, s);
    }
    if (s.side && s.side !== side && isBack(value, limit, s.side)) {
      s.side = null;
      s.readings = 0;
    }
    if (!side) {
      if (!s.side) this.states.delete(key);
      return null;
    }
    const at = (side === "low" ? limit.low : limit.high)!;
    if (s.side === side) {
      if (now - s.told < REPEAT_MS) return null;
      s.told = now;
      return { kind: "again", side, limit: at };
    }
    if (++s.readings < READINGS_NEEDED) return null;
    s.side = side;
    s.told = now;
    return { kind: "start", side, limit: at };
  }

  forget(key: number): void {
    this.states.delete(key);
  }

  clear(): void {
    this.states.clear();
  }
}
