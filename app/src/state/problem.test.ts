// The hint after a failure: once per problem and run, never on the road,
// and what the interface hands over for the report.
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

const handlers = new Map<string, (payload: never) => void>();
let draft = JSON.stringify({ error: "No answer" });
const calls: { name: string; args: unknown }[] = [];
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  on: (name: string, fn: (payload: never) => void) => {
    handlers.set(name, fn);
    return () => handlers.delete(name);
  },
  call: (name: string, args: unknown) => {
    calls.push({ name, args });
    if (name === "problem_reports") return Promise.resolve({ receiver: false, waiting: [], sent: [] });
    if (name === "problem_draft") return Promise.resolve(draft);
    return Promise.resolve(null);
  },
}));
const toasts: unknown[][] = [];
vi.mock("../components/Toast", () => ({ toast: (...args: unknown[]) => toasts.push(args) }));

import { navStore } from "../shell/nav";
import { problemIssue } from "../lib/reportText";
import { driving, noteCable, noteChips, noticeFailure, problemInput, problemKey, problemStore, saysNothing, startProblems } from "./problem";
import { session, settingsStore } from "./session";

const fire = (name: string, payload: unknown) => handlers.get(name)!(payload as never);
const settle = () => new Promise((r) => setTimeout(r, 0));

beforeAll(async () => {
  vi.stubGlobal("window", { addEventListener: () => undefined, removeEventListener: () => undefined });
  startProblems();
  await settle();
});

afterEach(() => {
  toasts.length = 0;
  calls.length = 0;
  navStore.set({ page: "start" });
  problemStore.set({ receiver: false, open: null });
});

describe("the hint after a failure", () => {
  it("comes once per problem", () => {
    fire("failed", { error: "COM3 does not answer", link: "serial" });
    fire("failed", { error: "COM4 does not answer", link: "serial" });
    expect(toasts).toHaveLength(2);
    expect(String(toasts[0]![0])).toContain("COM3 does not answer\n");
    // The same problem at another port: the error, but no question again.
    expect(toasts[1]![0]).toBe("COM4 does not answer");
  });

  it("numbers do not make a new problem", () => {
    expect(problemKey("connect", "COM3: 5 tries")).toBe(problemKey("connect", "COM12: 7 tries"));
    expect(problemKey("connect", "a")).not.toBe(problemKey("lost", "a"));
  });

  it("asks nothing in driving mode, and later still does", () => {
    navStore.set({ page: "drive" });
    fire("closed", { lost: "The adapter is gone" });
    expect(toasts[0]![0]).toBe("The adapter is gone");
    expect(toasts[0]![3]).toBeUndefined();
    navStore.set({ page: "start" });
    expect(noticeFailure({ kind: "lost", error: "The adapter is gone" })).toBeTruthy();
  });

  it("asks nothing for the demo car", () => {
    session.set({ route: { kind: "demo", device: "" } });
    expect(noticeFailure({ kind: "error", error: "demo trouble" })).toBeUndefined();
    session.set({ route: null });
  });

  it("a cancelled scan is no failure", () => {
    fire("uds_scan_finished", { present: 0, withFaults: 0, cancelled: true, note: "" });
    expect(toasts).toHaveLength(0);
    fire("uds_scan_finished", { present: 0, withFaults: 0, cancelled: false, note: "" });
    expect(toasts).toHaveLength(1);
  });

  it("a moving car counts as driving for a minute", () => {
    // Long ago, so the tests after this one stand still.
    vi.useFakeTimers({ now: Date.now() - 3_600_000 });
    fire("live_values", { rows: [{ pid: 0x0d, value: 42 }] });
    expect(driving()).toBe(true);
    vi.advanceTimersByTime(61_000);
    expect(driving()).toBe(false);
    vi.useRealTimers();
  });
});

// Issue 356: a search over the K-line cable of a phone. The report had the
// system, the language and the page, and nothing else.
describe("a search nobody answered", () => {
  const input = () => {
    const press = toasts[0]![3] as { run: () => void };
    press.run();
    return problemInput(problemStore.get().open!, "", "");
  };

  it("says which cable it was and why it did not open", () => {
    noteChips([{ device: "/dev/bus/usb/001/002", description: "Cable of Sam", likelyAdapter: true, chipGuess: "FTDI FT232R" }]);
    noteCable("/dev/bus/usb/001/002");
    fire("scan_finished", { present: 0, withFaults: 0, cancelled: false, error: "The cable does not open" });
    const report = input();
    expect(report).toMatchObject({ kind: "scan", error: "The cable does not open", link: "kkl", adapter: "FTDI FT232R", connected: "no", found: "" });
    // Neither the port nor what the cable calls itself.
    expect(JSON.stringify(report)).not.toMatch(/usb|Sam/);
  });

  it("says how many units it asked", () => {
    noteCable("j2534:C:/x.dll");
    fire("scan_started", { total: 17 });
    fire("scan_finished", { present: 0, withFaults: 0, cancelled: false, error: "Nobody answers" });
    expect(input()).toMatchObject({ link: "j2534", adapter: "", found: "0 of 17 control units" });
  });

  it("takes the reason of the search over the adapter too", () => {
    session.set({ connected: true, adapter: "ELM327 v1.5", route: { kind: "ble", device: "x" }, haveFaults: true, faults: [] });
    fire("uds_scan_started", { total: 40, generic: true });
    fire("uds_scan_finished", { present: 0, withFaults: 0, cancelled: false, note: "The adapter refuses" });
    expect(input()).toMatchObject({ error: "The adapter refuses", link: "ble", adapter: "ELM327 v1.5", connected: "yes", found: "0 of 40 control units; 0 codes" });
    session.set({ connected: false, adapter: "", route: null, haveFaults: false });
  });
});

describe("a report the user starts", () => {
  const manual = () => problemInput({ kind: "manual", error: "" }, "", "");

  it("names the last failure and the last search, until the next car", () => {
    fire("failed", { error: "The adapter is silent", link: "tcp" });
    fire("uds_scan_started", { total: 9, generic: true });
    fire("uds_scan_finished", { present: 3, withFaults: 2, cancelled: false, note: "" });
    expect(manual()).toMatchObject({ error: "", details: "Last error: The adapter is silent", found: "3 of 9 control units, 2 with codes" });
    fire("connected", { again: true });
    expect(manual().details).not.toBe("");
    fire("connected", {});
    expect(manual()).toMatchObject({ details: "", found: "" });
  });

  it("is known to say nothing when there is nothing to say", () => {
    // The report of issue 356, word for word.
    const empty = { format: "caruspex-report", version: 1, kind: "scan", app: "0.32.0", system: "android aarch64", language: "ru", page: "scan" };
    expect(saysNothing(JSON.stringify(empty))).toBe(true);
    // None of these is about the problem.
    expect(saysNothing(JSON.stringify({ ...empty, connected: "no", bluetooth: "allowed, on", words: "It hangs" }))).toBe(true);
    for (const key of ["error", "link", "adapter", "found", "details", "waits", "trace"]) expect(saysNothing(JSON.stringify({ ...empty, [key]: "x" })), key).toBe(false);
    expect(saysNothing(JSON.stringify({ ...empty, trace: ["1.20 = page: scan", "1.30 = pressed: Problem melden"] }))).toBe(true);
    expect(saysNothing(JSON.stringify({ ...empty, trace: ["1.20 = page: scan", "2.00 > ATZ -> "] }))).toBe(false);
  });
});

describe("by itself", () => {
  it("sends only with the setting on and somebody to send to", async () => {
    const sends = () => calls.filter((c) => c.name === "problem_send").length;
    const auto = { ...settingsStore.get().values, autoReport: true };
    settingsStore.set({ values: auto });
    expect(noticeFailure({ kind: "error", error: "no receiver" })).toBeTruthy();
    await settle();
    expect(sends()).toBe(0);
    problemStore.set({ receiver: true });
    expect(noticeFailure({ kind: "error", error: "with receiver" })).toBeUndefined();
    await settle();
    expect(sends()).toBe(1);
    // Nobody is there to ask for a sentence: an empty report stays here.
    draft = JSON.stringify({ kind: "scan" });
    expect(noticeFailure({ kind: "scan", error: "" })).toBeUndefined();
    await settle();
    expect(sends()).toBe(1);
    settingsStore.set({ values: { ...auto, autoReport: false } });
    expect(noticeFailure({ kind: "error", error: "setting off" })).toBeTruthy();
    await settle();
    expect(sends()).toBe(1);
  });
});

describe("the report", () => {
  it("knows the car of a lost connection", () => {
    session.set({ connected: true, adapter: "ELM327 v1.5", protocol: "ISO 15765-4", route: { kind: "ble", device: "AA:BB" }, vin: "X" });
    session.set({ connected: false, adapter: "", protocol: "", route: null, vin: "" });
    const input = problemInput({ kind: "lost", error: "gone", failed: true }, "", "");
    expect(input).toMatchObject({ link: "ble", adapter: "ELM327 v1.5", protocol: "ISO 15765-4" });
    // The address of the adapter is not even handed over.
    expect(JSON.stringify(input)).not.toContain("AA:BB");
    expect(problemInput({ kind: "manual", error: "" }, "", "").adapter).toBe("");
  });

  it("fits into the address of a new issue, or is left to be pasted", () => {
    const text = JSON.stringify({ kind: "connect", error: "No answer from <address>\nmore", trace: ["x".repeat(60_000), "the last line"] }, null, 2);
    const { url, whole } = problemIssue({ text, packed: "x".repeat(9000) });
    expect(whole).toBe(false);
    expect(url.length).toBeLessThan(8000);
    const query = new URL(url).searchParams;
    expect(query.get("title")).toBe("Problem: No answer from <address>");
    expect(query.get("body")).toContain("[Please paste the report here");
  });
});
