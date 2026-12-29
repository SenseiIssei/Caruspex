// What a measuring block of a VAG engine unit says about the throttle.
import type { LiveRow } from "../api";

// The blocks of the basic setting, where a percent value is the throttle. In
// others it is the load or a duty cycle (115 and 118: boost control).
const THROTTLE_BLOCKS = [60, 98];

export function throttleValues(group: number, rows: readonly Pick<LiveRow, "unit" | "value">[]): { angle: number | null; rpm: number | null } {
  let angle: number | null = null;
  let rpm: number | null = null;
  for (const { unit, value } of rows) {
    if (unit === "1/min") rpm = value;
    // The core may name the angle unit in either language.
    if (THROTTLE_BLOCKS.includes(group) && ["%", "Grad", "deg", "°"].includes(unit)) angle = value;
  }
  return { angle, rpm };
}
