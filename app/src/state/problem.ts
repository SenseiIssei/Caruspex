// Reporting a problem: which one the window is about, when the quiet hint
// after a failure appears, and what goes into the report. The backend
// (problem.rs) cleans it, adds the last exchanges with the car and sends it.
import { call, on, type CrashReport, type ProblemInput } from "../api";
import { toast, type ToastAction } from "../components/Toast";
import { language, translator } from "../i18n";
import { onApp, createStore } from "../lib/store";
import { navStore } from "../shell/nav";
import { session, settingsStore, type SessionState } from "./session";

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
let before: Pick<SessionState, "route" | "adapter" | "protocol" | "identity" | "vin"> = session.get();

export function problemInput(problem: Problem, words: string, contact: string): ProblemInput {
  const s = problem.kind === "lost" ? before : session.get();
  const car = s.identity;
  return {
    kind: problem.kind,
    failed: problem.failed ?? false,
    language: language(),
    page: navStore.get().page,
    error: problem.error,
    words,
    contact,
    details: problem.crash?.text ?? "",
    link: problem.kind === "connect" ? lastLink : (s.route?.kind ?? ""),
    adapter: s.adapter,
    protocol: s.protocol,
    brand: car?.known ? car.brand : "",
    model: car?.known ? car.title : "",
    year: car?.known ? car.year : 0,
    vin: s.vin,
  };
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
    const question = noticeFailure(problem);
    const action = driving() ? undefined : { label: tr("Problem melden"), run: () => reportProblem(problem) };
    toast(question ? `${problem.error}\n${question}` : problem.error, "error", question ? 12000 : 6000, action);
  };
  // A scan nobody answered is a failure too, though not an error.
  const nothing = ({ present, cancelled }: { present: number; cancelled: boolean }) => {
    if (present > 0 || cancelled) return;
    const problem: Problem = { kind: "scan", error: "", failed: true };
    const question = noticeFailure(problem);
    if (question) toast(question, "info", 12000, { label: tr("Problem melden"), run: () => reportProblem(problem) });
  };
  const stops = [
    session.subscribe(() => {
      const s = session.get();
      if (s.connected) before = { route: s.route, adapter: s.adapter, protocol: s.protocol, identity: s.identity, vin: s.vin };
    }),
    on("live_values", ({ rows }) => {
      for (const row of rows) if (row.pid === 0x0d && row.value > 0) movedAt = Date.now();
    }),
    // link: only when connecting failed.
    on("failed", ({ error, link }) => {
      if (link) lastLink = link;
      failure({ kind: link ? "connect" : "error", error, failed: true });
    }),
    on("crash_report", (report) => void onCrash(report, true)),
    on("uds_scan_finished", nothing),
    on("scan_finished", nothing),
    on("bmw_scan_finished", nothing),
    // The adapter's own Wi-Fi has no internet; after it there may be some.
    on("closed", ({ lost }) => {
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
