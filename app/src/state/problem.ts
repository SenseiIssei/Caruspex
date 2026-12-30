// Reporting a problem: which one the window is about, when the quiet hint
// after a failure appears, and what goes into the report. The backend
// (problem.rs) cleans it, adds the last exchanges with the car and sends it.
import { call, on, type CrashReport, type ProblemInput, type SerialPortInfo } from "../api";
import { toast, type ToastAction } from "../components/Toast";
import { language, translator } from "../i18n";
import { onApp, createStore } from "../lib/store";
import { navStore } from "../shell/nav";
import { session, settingsStore, type SessionState } from "./session";
import { recognised, waits } from "./steps";

const tr = translator("caruspex::Problem");

export interface Problem {
  // "connect", "lost", "scan", "error", "crash", "manual"
  kind: string;
  error: string;
  // It is about the last failure, not about the latest exchanges.
  failed?: boolean;
  // A crash report on this computer (crash.rs).
  crash?: CrashReport;
  // The part that crashed was the connection to the car.
  live?: boolean;
  // The cable of a search on the K-line, which needs no connection.
  cable?: { link: string; adapter: string };
}

export const problemStore = createStore<{ open: Problem | null; receiver: boolean }>({ open: null, receiver: false });

export function reportProblem(problem: Partial<Problem> = {}): void {
  problemStore.set({ open: { kind: "manual", error: "", ...problem } });
}

export function closeProblem(): void {
  const { open } = problemStore.get();
  if (open?.crash) void call("crash_report_done", { path: open.crash.path }).catch(() => undefined);
  problemStore.set({ open: null });
}

// How the adapter was to be reached when connecting failed last.
let lastLink = "";

// The last connection: when it is lost, the session has forgotten it before
// anybody can report that.
let before: Pick<SessionState, "route" | "adapter" | "protocol" | "identity" | "vin" | "unitVin"> = session.get();

// The chip of each cable by its port, and the cable the K-line was asked
// over last. Only the chip gets into a report, never the port's name.
let chips = new Map<string, string>();
let cable: Problem["cable"];

export function noteChips(ports: readonly SerialPortInfo[]): void {
  chips = new Map(ports.map((p) => [p.device, p.chipGuess ?? ""]));
}

export function noteCable(device: string): void {
  // TP 2.0 (worker.rs TP20_DEVICE) and the connected adapter (ADAPTER_DEVICE)
  // are the connection there is. "stn:COM3" (BmwPage.tsx) is an OBDLink, not a
  // cable.
  if (device === "tp20" || device === "adapter" || device.startsWith("stn:")) cable = undefined;
  else cable = { link: device.startsWith("j2534:") ? "j2534" : "kkl", adapter: chips.get(device) ?? "" };
}

// For the report button at a message of the pages for the K-line (issue 356).
export const lastCable = (): Problem["cable"] => cable;

// What the last search found, and the last failure since the car was
// connected: a report without an error of its own names both.
let asked = 0;
let found = "";
let lastError = "";

function noteScan({ present, withFaults, cancelled }: { present: number; withFaults: number; cancelled: boolean }): void {
  const faults = withFaults > 0 ? `, ${withFaults} with codes` : "";
  found = asked > 0 ? `${present} of ${asked} control units${faults}${cancelled ? ", cancelled" : ""}` : "";
  asked = 0;
}

export function problemInput(problem: Problem, words: string, contact: string): ProblemInput {
  const now = session.get();
  const s = problem.kind === "lost" ? before : now;
  const car = s.identity;
  const codes = now.haveFaults ? `${now.faults.length} codes` : "";
  const earlier = !problem.error && lastError ? `Last error: ${lastError}` : "";
  return {
    kind: problem.kind,
    failed: problem.failed ?? false,
    language: language(),
    page: navStore.get().page,
    error: problem.error,
    words,
    contact,
    details: problem.crash?.text ?? earlier,
    link: problem.cable?.link ?? (problem.kind === "connect" ? lastLink : (s.route?.kind ?? "")),
    connected: now.connected ? "yes" : "no",
    found: [found, codes].filter(Boolean).join("; "),
    adapter: problem.cable?.adapter ?? s.adapter,
    protocol: s.protocol,
    brand: car?.known ? car.brand : "",
    model: car?.known ? car.title : "",
    year: car?.known ? car.year : 0,
    vin: s.vin || (s.unitVin?.vin ?? ""),
    recognised: now.connected || s === before ? recognised(s) : "",
    waits: waits(),
    values: now.supportedPids.length,
    units: now.udsEcus.length,
  };
}

// Whether a report says nothing about the problem apart from what the user
// writes: no error, no adapter, no exchanges. Then only a sentence of the
// user helps (issue 356). Pages and buttons alone are no help.
export function saysNothing(text: string): boolean {
  const report = JSON.parse(text) as Record<string, unknown>;
  if (["error", "link", "adapter", "found", "details", "running", "waits"].some((key) => key in report)) return false;
  return ![report.trace ?? []].flat().some((line) => !/^([\d.]+ =|~) /.test(String(line)));
}

// Nobody is asked anything on the road: not on the page for driving, and
// not within a minute of the car saying it moves.
let movedAt = -Infinity;

export function driving(): boolean {
  return navStore.get().page === "drive" || Date.now() - movedAt < 60_000;
}

// The demo car and a recording have no problems worth a report.
export function playing(): boolean {
  const kind = (session.get().route ?? before.route)?.kind;
  return kind === "demo" || kind === "replay";
}

// Two errors that differ only in a number (a port, a count) are one problem.
export function problemKey(kind: string, error: string): string {
  return `${kind}|${error.replace(/\d+/g, "#")}`;
}

// Set by state/wholeCheckOpen.ts, which needs this file.
let wholeCheckOpen = (): boolean => false;

export function noteWholeCheck(open: () => boolean): void {
  wholeCheckOpen = open;
}

const told = new Set<string>();

// Something failed. Returns the question to show with it, once per problem
// and run; with the setting on, the report goes out without one.
export function noticeFailure(problem: Problem): string | undefined {
  if (driving() || playing()) return undefined;
  const key = problemKey(problem.kind, problem.error);
  if (told.has(key)) return undefined;
  told.add(key);
  const { receiver } = problemStore.get();
  if (receiver && settingsStore.get().values.autoReport) {
    void sendQuietly(problem);
    return undefined;
  }
  return receiver ? tr("Das hat nicht geklappt. Anonym melden?") : tr("Das hat nicht geklappt. Möchtest du es melden?");
}

async function sendQuietly(problem: Problem): Promise<boolean> {
  try {
    const text = await call("problem_draft", { input: problemInput(problem, "", "") });
    if (saysNothing(text)) return false;
    await call("problem_send", { text, automatic: true });
    return true;
  } catch {
    return false;
  }
}

async function onCrash(crash: CrashReport, live: boolean): Promise<void> {
  // Not in the middle of a drive: the report stays on this computer and is
  // offered at the next start.
  if (driving()) return;
  const error = crash.text.split("\n").find((l) => l.startsWith("Message: "))?.slice("Message: ".length) ?? "";
  const problem: Problem = { kind: "crash", error, failed: live, crash, live };
  if (problemStore.get().receiver && settingsStore.get().values.autoReport && (await sendQuietly(problem))) {
    void call("crash_report_done", { path: crash.path }).catch(() => undefined);
    if (live) toast(crashTitle(true), "warning", 12000);
    return;
  }
  // A window that is already open stays as it is.
  if (!problemStore.get().open) problemStore.set({ open: problem });
}

export function crashTitle(live: boolean): string {
  const crash = translator("caruspex::Crash");
  return live ? crash("Ein Teil von Caruspex ist abgestürzt") : crash("Caruspex wurde beim letzten Mal unerwartet beendet");
}

function retry(): void {
  if (problemStore.get().receiver) void call("problem_retry").catch(() => undefined);
}

// The button at any other error message; none on the road.
export function reportAction(error: string): ToastAction | undefined {
  return driving() ? undefined : { label: tr("Problem melden"), run: () => reportProblem({ kind: "error", error }) };
}

// Once, with the window. Returns how to stop.
export function startProblems(): () => void {
  let stopped = false;
  void (async () => {
    const reports = await call("problem_reports").catch(() => null);
    if (stopped) return;
    if (reports) problemStore.set({ receiver: reports.receiver });
    const pending = await call("crash_report_pending").catch(() => null);
    if (pending && !stopped) await onCrash(pending, false);
    retry();
  })();
  const failure = (problem: Problem) => {
    // The window of the whole check says it, and has it in its file.
    if (wholeCheckOpen()) return;
    const question = noticeFailure(problem);
    const action = driving() ? undefined : { label: tr("Problem melden"), run: () => reportProblem(problem) };
    toast(question ? `${problem.error}\n${question}` : problem.error, "error", question ? 12000 : 6000, action);
  };
  // A scan nobody answered is a failure too, though not an error.
  const scanned = (end: { present: number; withFaults: number; cancelled: boolean; error?: string; note?: string }, over?: Problem["cable"]) => {
    noteScan(end);
    if (end.present > 0 || end.cancelled) return;
    if (wholeCheckOpen()) return;
    // Why, if the search knows it: the cable did not open, nobody answered.
    const problem: Problem = { kind: "scan", error: end.error || end.note || "", failed: true, cable: over };
    lastError = problem.error || lastError;
    const question = noticeFailure(problem);
    if (question) toast(question, "info", 12000, { label: tr("Problem melden"), run: () => reportProblem(problem) });
  };
  const stops = [
    session.subscribe(() => {
      const s = session.get();
      if (s.connected) before = { route: s.route, adapter: s.adapter, protocol: s.protocol, identity: s.identity, vin: s.vin, unitVin: s.unitVin };
    }),
    on("live_values", ({ rows }) => {
      for (const row of rows) if (row.pid === 0x0d && row.value > 0) movedAt = Date.now();
    }),
    // link: only when connecting failed.
    on("failed", ({ error, link }) => {
      if (link) lastLink = link;
      lastError = error;
      failure({ kind: link ? "connect" : "error", error, failed: true });
    }),
    on("crash_report", (report) => void onCrash(report, true)),
    on("connected", ({ again }) => {
      if (!again) found = lastError = "";
    }),
    on("uds_scan_started", ({ total }) => void (asked = total)),
    on("scan_started", ({ total }) => void (asked = total)),
    on("bmw_scan_started", ({ total }) => void (asked = total)),
    on("uds_scan_finished", (end) => scanned(end)),
    on("scan_finished", (end) => scanned(end, cable)),
    on("bmw_scan_finished", (end) => scanned(end, cable)),
    // The adapter's own Wi-Fi has no internet; after it there may be some.
    on("closed", ({ lost }) => {
      if (lost) lastError = lost;
      if (lost) failure({ kind: "lost", error: lost, failed: true });
      retry();
    }),
    onApp<string>("dev:page", (name) => {
      if (name === "problem") reportProblem({ kind: "connect", error: "The adapter does not answer.", failed: true });
    }),
  ];
  window.addEventListener("online", retry);
  return () => {
    stopped = true;
    window.removeEventListener("online", retry);
    for (const stop of stops) stop();
  };
}
