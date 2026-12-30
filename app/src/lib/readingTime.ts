// When a reading was taken, on the clock of the page. The core sends the
// values of several rounds in one event, so the moment of arrival is too
// coarse for a chart, a recording or a sum over time.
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

// A longer gap is a pause in the measurement, not something the car did. The
// trip computer of the backend sees it the same way.
const PAUSE_MS = 5000;

// How long something was measured, without the pauses.
export class MeasuredTime {
  ms = 0;
  private latest: number | null = null;

  add(takenAt: number): void {
    if (this.latest !== null) {
      const gap = takenAt - this.latest;
      if (gap <= 0) return;
      if (gap <= PAUSE_MS) this.ms += gap;
    }
    this.latest = takenAt;
  }

  reset(): void {
    this.ms = 0;
    this.latest = null;
  }
}
