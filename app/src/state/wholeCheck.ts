// "Auto komplett prüfen": the jobs of the pages one after the other
// (state/readAll.ts), with a raw log of everything that is said to the
// adapter, so that somebody else can find out why something is missing. It
// only reads, and it stops when the car moves. Loaded with its window.
import { call, type CheckFile, type PidPackInfo } from "../api";
import { problemInput } from "./problem";
import { answerOf, READ, readAllStore, readEverything, readUnits, type ReadAllState, type Step, type StepState } from "./readAll";
import { session, type SessionState } from "./session";
import { testRun } from "./testReport";
import { lastWay } from "./wholeCheckOpen";

export interface CheckResult {
  file: CheckFile;
  run: ReadAllState;
  // What there is to say about it: units that answered.
  units: number;
  connected: boolean;
  // The car began to move, so the rest was left out.
  moved: boolean;
}

async function connect(go: () => void): Promise<StepState> {
  const end = await answerOf(["connected", "failed"], () => Promise.resolve(go()));
  return end?.event === "connected" ? "done" : "failed";
}

async function adapter(): Promise<StepState> {
  const end = await answerOf(["adapter_report", "failed"], () => call("probe_adapter"));
  return end?.event === "adapter_report" && end.payload && "row" in end.payload && end.payload.row.reachable ? "done" : "failed";
}

// The manufacturer values Caruspex knows for this car, as on "Alle Werte":
// none that sets off an alarm, and none a second time.
async function carKeys(): Promise<number[]> {
  const generationId = session.get().identity?.generation?.id ?? null;
  if (generationId === null) return [];
  const year = session.get().identity?.year ?? 0;
  const [ids, packs, own] = await Promise.all([
    call("packs_for_car", { generationId }),
    call("pid_packs"),
    call("obdb_packs", { generationId, year }).catch((): PidPackInfo[] => []),
  ]);
  const mine = [...packs.filter((p) => ids.includes(p.id)), ...own.filter((p) => !p.listen)];
  return [...new Set(mine.flatMap((p) => p.values.filter((v) => !v.alarm && !v.twin).map((v) => v.key)))];
}

async function values(): Promise<StepState> {
  const standard = await answerOf(["check_values"], () => call("check_values"));
  if (!standard) return "failed";
  if (standard.payload.cancelled) return "stopped";
  const keys = await carKeys().catch(() => []);
  if (keys.length > 0) {
    const end = await answerOf(["car_values_finished"], () => call("read_car_values", { keys }));
    if (end?.payload.cancelled) return session.get().connected ? "stopped" : "failed";
  }
  return standard.payload.asked > standard.payload.missing.length ? "done" : "failed";
}

// Nothing is asked of a car that moves. One that does not tell its speed is
// checked: on many the speed is what is missing.
async function moves(): Promise<boolean> {
  const end = await answerOf(["check_standing"], () => call("check_standing"));
  return end?.payload.moving ?? false;
}

export async function checkWholeCar(): Promise<CheckResult> {
  const way = session.get().connected ? null : lastWay();
  let car: SessionState = session.get();
  let wasConnected = car.connected;
  let moved = false;
  // When the connection is lost, the session forgets what was read.
  const off = session.subscribe(() => {
    const now = session.get();
    if (!now.connected) return;
    wasConnected = true;
    car = now;
  });
  const standing = (read: () => Promise<StepState>) => async (): Promise<StepState> => {
    if (!session.get().connected) return "stopped";
    moved ||= await moves();
    return moved ? "stopped" : read();
  };
  const steps: Step[] = [
    ["adapter", standing(adapter)],
    ["car", standing(READ.car)],
    ["values", standing(values)],
    ["faults", standing(READ.faults)],
    // Every address, also those an earlier search found empty.
    ["units", standing(() => readUnits(true))],
  ];
  if (way) steps.unshift(["connect", () => connect(way)]);
  await call("check_begin", { network: car.route?.kind === "enet" });
  try {
    const run = await readEverything(steps);
    const { lines, codes } = testRun(car, run);
    if (moved) lines.push("Stopped because the car moved.");
    if (codes.length > 0) lines.push(`Fault codes: ${codes.join(", ")}`);
    const kind = !wasConnected ? "connect" : session.get().connected ? "check" : "lost";
    const input = { ...problemInput({ kind, error: "" }, "", ""), kind: "check", details: lines.join("\n") };
    const file = await call("check_finish", { input });
    return { file, run, units: car.udsEcus.length, connected: wasConnected, moved };
  } finally {
    off();
  }
}

// Ends the check that runs; what it wrote down goes too.
export function giveUp(): void {
  if (readAllStore.get().running) readAllStore.set({ stopping: true });
  if (session.get().connected) void call("cancel_scan");
  void call("check_forget").catch(() => undefined);
}
