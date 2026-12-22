// Smallest, largest and average reading per live value since the
// measurement started: four numbers per value, never the readings.
export interface LiveStat {
  min: number;
  max: number;
  mean: number;
  count: number;
}

export class LiveStats {
  private byKey = new Map<number, LiveStat>();

  add(key: number, value: number): void {
    if (!Number.isFinite(value)) return;
    const s = this.byKey.get(key);
    if (!s) {
      this.byKey.set(key, { min: value, max: value, mean: value, count: 1 });
      return;
    }
    if (value < s.min) s.min = value;
    if (value > s.max) s.max = value;
    s.count++;
    // A running mean: a sum over hours would lose the small digits.
    s.mean += (value - s.mean) / s.count;
  }

  get(key: number): LiveStat | undefined {
    return this.byKey.get(key);
  }

  clear(): void {
    this.byKey.clear();
  }
}
