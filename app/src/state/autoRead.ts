// A car Caruspex meets for the first time is read out completely without a
// press: whoever plugs in an adapter wants to know what is wrong, not which
// button finds out. It asks exactly what "Alles auslesen" asks, and only when
// nothing speaks against it: never while driving, never on a car whose alarm
// this can set off, and it makes way as soon as somebody wants something
// else from the adapter.
import { call, on } from "../api";
import { demoClockOn } from "../lib/demoClockFlag";
import { navStore } from "../shell/nav";
import type { PageId } from "../shell/pages";
import { DEMO_VIN } from "../lib/vehicleIdentity";
import { findCar } from "./garage";
import { anyLive } from "./liveRun";
import { READ, answerOf, readAllStore, readEverything, recognised, stopReading, type Step } from "./readAll";
import { session, type SessionState } from "./session";
import { wholeCheckStore } from "./wholeCheckOpen";

// Pages that want nothing from the adapter, or show what is being read. On
// any other one a value would wait behind the units for a minute.
const GOES_ON: readonly PageId[] = ["start", "todo", "faults", "ecus", "garage", "vehicles", "glossary", "lexicon", "settings"];

// Read in this run. A car that is not in the garage (the demo car can be
// one) has no other mark.
const done = new Set<string>();

const quiet = (): boolean => GOES_ON.includes(navStore.get().page) && !wholeCheckStore.get().open && !anyLive() && !demoClockOn();

/** Whether this car is met for the first time, on this connection. Without a
 *  known brand nobody can say whether reading sets off its alarm; the demo
 *  car has neither. */
export function isNewCar(s: SessionState): boolean {
  const id = s.carId || s.vin;
  if (!s.connected || s.j1939 || s.port === "kkl" || !s.vin || done.has(id)) return false;
  if (!s.identity?.known || (!s.identity.codeBrand && s.vin !== DEMO_VIN)) return false;
  const car = findCar(id);
  return !car || car.firstSeen >= s.connectedAt;
}

// The quick look right after connecting had the fault memory already.
const STEPS: readonly Step[] = [
  ["car", READ.car],
  ["faults", () => (session.get().haveFaults ? Promise.resolve("done") : READ.faults())],
  ["units", READ.units],
];

async function readNewCar(): Promise<void> {
  // The data of the car come right after connecting; the garage and the
  // name of the car follow them.
  const details = await answerOf(["freeze_frames"], () => Promise.resolve());
  if (!details) return;
  await recognised();
  await readOnce();
}

async function readOnce(): Promise<void> {
  const { vin, identity } = session.get();
  if (!isNewCar(session.get()) || !quiet()) return;
  const brand = identity?.codeBrand ?? "";
  if (brand && (await call("alarm_notice", { brand }).catch(() => "?"))) return;
  const standing = await answerOf(["check_standing"], () => call("check_standing"));
  if (!standing?.payload.known || standing.payload.moving) return;
  const now = session.get();
  if (now.vin !== vin || !isNewCar(now) || !quiet()) return;
  const id = now.carId || now.vin;
  done.add(id);
  const end = await readEverything(STEPS, true);
  if (!readAllStore.get().madeWay) return;
  // The last unit was through before the stop came.
  if (end.steps?.units === "done") readAllStore.set({ madeWay: false });
  else done.delete(id);
}

// The page that was open gives its values back first.
const BACK_MS = 1000;
let back: ReturnType<typeof setTimeout> | undefined;

// Stops for another page, and goes on once the person is back.
function makeWay(): void {
  const { running, byItself, stopping, madeWay } = readAllStore.get();
  if (running && byItself) {
    if (!quiet() && !stopping) stopReading(true);
    return;
  }
  // A run by hand meanwhile reads the same and has no madeWay.
  if (running || !madeWay) return;
  clearTimeout(back);
  back = setTimeout(() => {
    const now = readAllStore.get();
    if (!now.madeWay || !quiet() || now.running) return;
    readAllStore.set({ madeWay: false });
    void readOnce();
  }, BACK_MS);
}

let wired = false;

export function startAutoRead(): void {
  if (wired) return;
  wired = true;
  on("connected", ({ again }) => {
    if (!again) void readNewCar();
  });
  navStore.subscribe(makeWay);
  readAllStore.subscribe(makeWay);
  wholeCheckStore.subscribe(makeWay);
}
