// The speed readings of a running performance measurement. The analysis
// gets the readings again and again while the car drives; all of them since
// the start would grow without end, so readings no open run can need any
// more are dropped and the best run so far is kept here instead.
import type { SpeedSample, TimedRun } from "../api";

/** Readings of the last seconds always stay, for the measured rate. */
const KEEP_SECONDS = 10;
/** No run is longer; the limit for a drive without a stop. */
const LONGEST_SECONDS = 180;
/** km/h; below this the car stands (STANDSTILL in performance_timer.rs). */
const STANDSTILL = 0.5;

/** How many of the readings can go once they were analysed: a stop ends
 * every run, so nothing before the last one is needed. Two standing
 * readings in a row make a stop; a single 0 may be a transmission error. */
export function spentSamples(samples: readonly SpeedSample[]): number {
  const last = samples[samples.length - 1];
  if (!last) return 0;
  let recent = samples.length - 1;
  while (recent > 0 && samples[recent - 1]!.t >= last.t - KEEP_SECONDS) recent--;
  let stop = recent;
  while (stop > 0 && !(samples[stop]!.kmh < STANDSTILL && samples[stop - 1]!.kmh < STANDSTILL)) stop--;
  let old = 0;
  while (old < recent && last.t - samples[old]!.t > LONGEST_SECONDS) old++;
  // The standing pair itself stays: a run starts at it.
  return Math.max(old, stop - 1, 0);
}

/** The better of two runs, as the analysis picks it: reliable before
 * unreliable, then faster, or shorter for braking. */
export function betterRun(a: TimedRun | undefined, b: TimedRun, byDistance: boolean): TimedRun {
  if (!a?.found) return b;
  if (!b.found) return a;
  if (a.reliable !== b.reliable) return a.reliable ? a : b;
  if (byDistance) return b.distanceMeters < a.distanceMeters ? b : a;
  return b.seconds < a.seconds ? b : a;
}
