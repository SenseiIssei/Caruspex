// What the battery page makes of the values a car gives. Health, charge and
// cell spread come from the backend (battery_values in crates/caruspex-record).

// In volts: some packs give the cells in millivolts.
export const inVolts = (value: number, unit: string): number => (unit === "mV" ? value / 1000 : value);
