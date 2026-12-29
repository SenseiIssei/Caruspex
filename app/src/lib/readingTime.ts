// When a reading was taken, on the clock of the page. The core sends the
// values of several rounds in one event, so the moment of arrival is too
// coarse for a chart, a recording or a sum over time.
// A longer gap is a pause in the measurement, not something the car did.
const PAUSE_MS = 5000;

// The time between two readings that was measured, 0 over a pause.
export function measuredBetween(beforeMs: number, nowMs: number): number {
  const ms = nowMs - beforeMs;
  return beforeMs < 0 || ms < 0 || ms > PAUSE_MS ? 0 : ms;
}

// The area under a value between two readings (value times seconds), for
// distances and amounts. Nothing over a pause: what happened then is unknown.
export function areaBetween(before: number, beforeMs: number, value: number, nowMs: number): number {
  return (0.5 * (before + value) * measuredBetween(beforeMs, nowMs)) / 1000;
}

export class ReadingTime {
  private shift: number | null = null;

  // For one event: tells for each of its rows the time in milliseconds
  // (performance.now). The core's clock runs evenly, so the distance between
  // the clocks stays as the first event had it and the times never go back.
  // Only a jump (the computer slept) sets it again.
  of(rows: readonly { time: number }[], now = performance.now()): (row: { time: number }) => number {
    const newest = rows[rows.length - 1];
    if (newest) {
      const here = now - newest.time * 1000;
      if (this.shift === null || Math.abs(here - this.shift) > 1000) this.shift = here;
    }
    const shift = this.shift ?? 0;
    return (row) => row.time * 1000 + shift;
  }
}
