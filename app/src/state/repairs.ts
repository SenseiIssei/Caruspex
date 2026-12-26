// "Does the repair hold?": the codes of the last clearing stay with the car
// in the garage. Later reads show whether a code came back, and the car says
// which of its self tests ran since then. Nothing here talks to the car.
import type { FaultRow, GarageCar, GarageCleared, RepairCheckRow } from "../api";
import { changeCar, isoNow } from "./garage";

// More codes than that at once point to the battery, not to single repairs.
const MAX_CODES = 30;

// A permanent code outlives the clearing, so it does not mean "came back".
const present = (faults: FaultRow[]) => new Set(faults.filter((f) => !f.permanent).map((f) => f.code));

// The memory was cleared; `faults` is what stood in it. Codes of an earlier
// clearing stay under watch, their time starts anew as the car's counters do.
export function noteCleared(carId: string, faults: FaultRow[], when = isoNow()): void {
  changeCar(carId, (car) => {
    const codes = new Map((car.cleared?.codes ?? []).map((c) => [c.code, { code: c.code, text: c.text }]));
    for (const f of faults) codes.set(f.code, { code: f.code, text: f.text });
    return codes.size > 0 ? { ...car, cleared: { when, codes: [...codes.values()].slice(-MAX_CODES) } } : null;
  });
}

// The faults of a new read: the first return of a cleared code is noted.
export function noteReturned(carId: string, faults: FaultRow[], when = isoNow()): void {
  changeCar(carId, (car) => {
    const now = present(faults);
    if (!car.cleared?.codes.some((c) => !c.back && now.has(c.code))) return null;
    const codes = car.cleared.codes.map((c) => (!c.back && now.has(c.code) ? { ...c, back: when } : c));
    return { ...car, cleared: { ...car.cleared, codes } };
  });
}

export function forgetCleared(carId: string): void {
  changeCar(carId, ({ cleared: _cleared, ...car }: GarageCar) => car);
}

// back: the code was read again. permanent: the car keeps it as a permanent
// code until its own test has passed often enough. open: the self test for it
// has not run yet. early: watched all the time, but too little driven.
// unknown: as early, and the car does not count warm-ups. holds: tested or
// driven enough without the code.
export type RepairState = "back" | "permanent" | "open" | "early" | "unknown" | "holds";

export interface RepairRow {
  code: string;
  text: string;
  state: RepairState;
  // When the code came back.
  back?: string;
  // The self test that judges it, absent for a code watched all the time.
  test?: string;
}

// Three warm-ups without the code: OBD II cars switch the warning lamp off
// after three good drives in a row, so this asks for no less.
export const ENOUGH_WARM_UPS = 3;

export function repairRows(cleared: GarageCleared, faults: FaultRow[], check: RepairCheckRow): RepairRow[] {
  const permanent = new Set(faults.filter((f) => f.permanent).map((f) => f.code));
  const { warmUps } = check;
  const driven: RepairState = warmUps === null ? "unknown" : warmUps < ENOUGH_WARM_UPS ? "early" : "holds";
  return cleared.codes.map(({ code, text, back }) => {
    if (back) return { code, text, state: "back", back };
    if (permanent.has(code)) return { code, text, state: "permanent" };
    const test = check.tests.find((x) => x.code === code);
    if (test) return { code, text, state: test.complete ? "holds" : "open", test: test.test };
    return { code, text, state: driven };
  });
}
