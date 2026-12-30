// A truck has two batteries in a row (24 V), and what is right for one
// battery holds for each of them. battery_test.rs tells them apart the same way.
const TWO_IN_A_ROW = 19;

export const batteriesInRow = (volts: number): 1 | 2 => (volts > TWO_IN_A_ROW ? 2 : 1);

/** The voltage of one battery. */
export const perBattery = (volts: number): number => volts / batteriesInRow(volts);
