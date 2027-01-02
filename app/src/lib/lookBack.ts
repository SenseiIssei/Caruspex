// The last minutes of live values, whether they are recorded or not: what
// comes only now and then is over before anyone thinks of recording it. A
// ring of fixed size, so a whole day takes no more memory than a minute.
import type { Sample } from "./sampleLog";

// Five minutes at a hundred readings a second, which hardly an adapter reaches.
export const RING = 32768;
// Slow cars would keep hours: older than this is left out when saving.
export const LONGEST = 600;

// Readings in the order of time, as the file wants them.
export interface Readings {
  length: number;
  at(i: number): Sample;
}

export class LookBack {
  // Seconds since `base`, good to a few milliseconds for days.
  private seconds: Float32Array | null = null;
  private values: Float64Array | null = null;
  private keys: Int32Array | null = null;
  private names = new Map<number, { name: string; unit: string }>();
  // Texts of text chain ends, by ring slot.
  private texts = new Map<number, string>();
  private base = 0;
  // Readings so far; the newest is at count - 1, modulo the ring.
  private count = 0;

  push(time: number, pid: number, name: string, value: number, unit: string, text?: string): void {
    if (!this.seconds || !this.values || !this.keys) {
      this.seconds = new Float32Array(RING);
      this.values = new Float64Array(RING);
      this.keys = new Int32Array(RING);
      this.base = time;
    }
    const known = this.names.get(pid);
    if (!known) this.names.set(pid, { name, unit });
    else if (known.name !== name || known.unit !== unit) {
      known.name = name;
      known.unit = unit;
    }
    const i = this.count++ % RING;
    this.seconds[i] = time - this.base;
    this.values[i] = value;
    this.keys[i] = pid;
    if (text !== undefined) this.texts.set(i, text);
    else this.texts.delete(i);
  }

  get empty(): boolean {
    return this.count === 0;
  }

  // What there is of the last ten minutes, counted from its first reading.
  // Only good until the next reading comes in.
  last(): Readings {
    const { seconds, values, keys } = this;
    const held = Math.min(this.count, RING);
    if (!seconds || !values || !keys || held === 0) return { length: 0, at: () => { throw new RangeError("empty"); } };
    const slot = (i: number) => (this.count - held + i) % RING;
    const newest = seconds[slot(held - 1)]!;
    let first = 0;
    while (seconds[slot(first)]! < newest - LONGEST) first++;
    const start = seconds[slot(first)]!;
    return {
      length: held - first,
      at: (n) => {
        const i = slot(first + n);
        const { name, unit } = this.names.get(keys[i]!)!;
        const text = this.texts.get(i);
        return { seconds: Math.max(0, seconds[i]! - start), pid: keys[i]!, name, value: values[i]!, unit, ...(text !== undefined ? { text } : {}) };
      },
    };
  }

  // Another car: gives the memory back too.
  clear(): void {
    this.seconds = this.values = this.keys = null;
    this.names.clear();
    this.texts.clear();
    this.count = 0;
  }

  bytes(): number {
    return (this.seconds?.byteLength ?? 0) + (this.values?.byteLength ?? 0) + (this.keys?.byteLength ?? 0);
  }
}
