// What the battery page makes of the values a car gives. Health, charge and
// cell spread follow the same order as the used car check (read_battery in
// app/src-tauri/src/worker/used_car.rs), so both show the same number.

export type BatteryValues = ReadonlyMap<string, number>;

// In volts: some packs give the cells in millivolts.
export const inVolts = (value: number, unit: string): number => (unit === "mV" ? value / 1000 : value);

const first = (v: BatteryValues, names: readonly string[]): number | undefined => {
  for (const name of names) if (v.has(name)) return v.get(name);
  return undefined;
};

// A battery computer that has not measured yet says 0: no battery that lets
// itself be asked has no capacity left or a cell without voltage.
const measured = (v: BatteryValues, name: string): number | undefined => {
  const value = v.get(name);
  return value !== undefined && value > 0 ? value : undefined;
};

/** Health in percent: as the car says it, else from the capacity now and new. */
export function batteryHealth(v: BatteryValues): number | undefined {
  const said = measured(v, "SOH") ?? measured(v, "SOH LBC");
  if (said !== undefined) return said;
  const full = measured(v, "Full kWh");
  const whenNew = v.get("BOL kWh");
  return full !== undefined && whenNew !== undefined && whenNew > 1 ? (100 * full) / whenNew : undefined;
}

/** Charge in percent: what the car shows its driver first. */
export const batteryCharge = (v: BatteryValues): number | undefined => first(v, ["SOC display", "SOC", "SOC BMS", "SOC LBC"]);

/** Between the highest and the lowest cell, in volts. */
export function cellSpread(v: BatteryValues): number | undefined {
  const said = v.get("Cell V diff");
  if (said !== undefined) return said;
  const max = measured(v, "Cell V max");
  const min = measured(v, "Cell V min");
  return max !== undefined && min !== undefined ? max - min : undefined;
}
