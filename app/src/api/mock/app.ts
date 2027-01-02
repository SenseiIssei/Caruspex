// App level commands for the browser preview: settings and the garage live
// in localStorage, files go through the browser's download and file picker.
import type {
  AiState,
  AppSettings,
  CalibrationCurveConfig,
  CalibrationObservation,
  CalibrationStepSession,
  FileFilter,
  GarageCar,
  OpenedTextFile,
  ProblemReports,
} from "../types";
import app from "../../../package.json";
import { isAndroid, isIos } from "../../lib/platform";
import { DEFAULT_SETTINGS } from "../types";
import { setCoreLanguage } from "./core";
import { applyPollInterval } from "./session";
import { emit, link, type PartialHandlers } from "./runtime";

// Android asks once whether Caruspex may install.
let mayInstall = false;

const SETTINGS_KEY = "caruspex.settings";
const GARAGE_KEY = "caruspex.garage";

function readJson<T>(key: string, fallback: T): T {
  try {
    const text = localStorage.getItem(key);
    return text ? (JSON.parse(text) as T) : fallback;
  } catch {
    return fallback;
  }
}

// "?ai" in the address: on from the start, with calls to look at.
const ai: AiState = { on: false, calls: [] };

function aiState(): AiState {
  if (ai.calls.length === 0 && new URLSearchParams(location.search).has("ai")) {
    ai.on = true;
    ai.calls = [
      { time: Date.now(), program: "Claude Desktop", tool: "read_fault_codes", state: "running" },
      { time: Date.now() - 20_000, program: "Claude Desktop", tool: "identify_car", state: "answered" },
      { time: Date.now() - 21_000, program: "", tool: "connect", state: "failed" },
    ];
  }
  return { ...ai };
}

function writeJson(key: string, value: unknown): void {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Private windows may refuse storage; the preview still works.
  }
}

function download(name: string, content: string | Blob, type = "text/plain"): void {
  const blob = content instanceof Blob ? content : new Blob([content], { type });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}

// Files picked through pick_open_path, by the name it returned.
const picked = new Map<string, File>();

function pickFile(filters: FileFilter[]): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = filters.flatMap((f) => f.extensions.map((e) => `.${e}`)).join(",");
    input.onchange = () => resolve(input.files?.[0] ?? null);
    input.addEventListener("cancel", () => resolve(null));
    input.click();
  });
}

// Prints an HTML document through a hidden frame; the browser offers
// "save as PDF" there.
function printHtml(html: string): void {
  const frame = document.createElement("iframe");
  frame.style.position = "fixed";
  frame.style.width = "0";
  frame.style.height = "0";
  frame.style.border = "0";
  document.body.appendChild(frame);
  const doc = frame.contentDocument;
  if (!doc) return;
  doc.open();
  doc.write(html);
  doc.close();
  setTimeout(() => {
    frame.contentWindow?.focus();
    frame.contentWindow?.print();
    setTimeout(() => frame.remove(), 1000);
  }, 250);
}

const failedSending = () => (["waiting", "busy", "refused"] as const).find((state) => state === new URLSearchParams(location.search).get("receiver"));

const sentReports: ProblemReports["sent"] = [];

const calCurves = new Map<string, Map<string, CalibrationCurveConfig>>();
const calObs = new Map<string, CalibrationObservation[]>();
let calStepSession: CalibrationStepSession | null = null;
let calSeq = 1;
const calKey = (carId: string, name: string) => carId + "::" + name;

export const appHandlers: PartialHandlers = {
  // Nothing runs in the background here, and a browser has no command line.
  set_foreground: () => undefined,
  write_report: () => false,
  cli_report_failed: () => undefined,
  app_info: () => ({ version: app.version, hasBle: true, accessories: false, platform: "browser", documentsDir: "~/Dokumente" }),
  set_language: async ({ code }) => {
    await setCoreLanguage(code);
  },
  // The sentences of the mock stay metric.
  set_units: () => undefined,
  // The browser has no window zoom to set; CSS zoom on the root does the same.
  set_zoom: ({ scale }) => {
    const root = document.getElementById("root");
    if (root) root.style.zoom = scale === 1 ? "" : String(scale);
  },
  // A browser has no such strips.
  set_system_bars: () => undefined,
  speak: () => false,
  stop_speaking: () => undefined,
  // ?store in the address: like an app from F-Droid, without a word on updates.
  from_store: () => new URLSearchParams(location.search).has("store"),
  // Made-up prices; the demo on the website asks nobody either.
  fuel_price: ({ country }) => {
    const [currency, petrol, diesel] = ({ US: ["USD", 1.043, 1.652], PL: ["PLN", 5.808, 6.79], GB: ["GBP", 1.48, 1.82], CA: ["CAD", 1.55, null] } as Record<string, [string, number, number | null]>)[country] ?? ["EUR", 1.919, 2.086];
    return { currency, petrol, diesel, date: new Date().toISOString().slice(0, 10), source: "European Commission, Weekly Oil Bulletin", rates: { EUR: 1, USD: 1.06, GBP: 0.83, CAD: 1.53, PLN: 4.45 } };
  },
  // ?update=1 in the address shows the update button and dialog.
  check_for_update: () =>
    new URLSearchParams(location.search).has("update")
      ? {
          version: "0.10.1",
          url: "https://github.com/SenseiIssei/Caruspex/releases/latest",
          notes: "**Neu**\n- Automatische Updates, signiert und geprüft\n- Kleinere Korrekturen",
          date: "2026-11-20T10:00:00Z",
          canInstall: !isIos,
        }
      : null,
  // Pretends to download for two seconds; the browser preview cannot install.
  // On Android it first says that it may not install, then that it was asked.
  open_install_settings: () => {
    mayInstall = true;
  },
  install_update: async () => {
    if (isAndroid && !mayInstall) return "notAllowed" as const;
    const total = 8 * 1024 * 1024;
    for (let i = 0; i <= 20; i++) {
      emit("update_progress", { received: (total * i) / 20, total });
      await new Promise((r) => setTimeout(r, 100));
    }
    return isAndroid ? ("asked" as const) : ("page" as const);
  },
  open_url: ({ url }) => {
    window.open(url, "_blank", "noopener");
  },
  // A web page cannot open the settings of the system.
  open_system_settings: () => undefined,
  // ?receiver in the address: with somebody to send to. ?receiver=waiting
  // (no internet), =busy or =refused shows what happens when it fails.
  problem_draft: ({ input }) => {
    const { vin: _vin, failed: _failed, details, ...rest } = input;
    const known = Object.entries(rest).filter(([, value]) => value !== "" && value !== 0);
    const trace = ["1.20 = connect (serial)", "1.31 > ATRV -> 12.4V", "3.90 > 01 00 -> SEARCHING... | UNABLE TO CONNECT"];
    const report = {
      format: "caruspex-report",
      version: 2,
      app: app.version,
      system: "browser",
      ...Object.fromEntries(known),
      ...(details ? { details: details.split("\n") } : {}),
      // Nothing was said to an adapter that never was there.
      ...(input.failed || input.connected === "yes" ? { trace } : {}),
    };
    return JSON.stringify(report, null, 2);
  },
  note_step: () => undefined,
  problem_packed: ({ text }) => `caruspex-report:1:${"x".repeat(Math.round(text.length / 4))}`,
  log_to_copy: ({ text }) => text,
  problem_send: async () => {
    await new Promise((r) => setTimeout(r, 600));
    const failed = failedSending();
    if (failed) return { state: failed, number: "" };
    sentReports.unshift({ number: "K7M4-2QX9", when: Math.floor(Date.now() / 1000), title: "The adapter does not answer." });
    return { state: "sent" as const, number: "K7M4-2QX9" };
  },
  problem_retry: () => undefined,
  problem_reports: () => ({ receiver: new URLSearchParams(location.search).has("receiver"), waiting: [], sent: [...sentReports] }),
  problem_forget: () => {
    sentReports.length = 0;
  },
  // "Auto komplett prüfen" (?page=whole-check): a short made-up log.
  check_begin: () => undefined,
  check_standing: () => emit("check_standing", { moving: false, known: link.connected }),
  check_values: async () => {
    await new Promise((r) => setTimeout(r, 800));
    emit("check_values", { asked: 24, missing: [0x5c], cancelled: false });
  },
  check_finish: async ({ input }) => {
    await new Promise((r) => setTimeout(r, 300));
    const report = [
      "Caruspex, check of the whole car",
      "",
      `app: ${app.version}`,
      `adapter: ${input.adapter || "?"}`,
      `protocol: ${input.protocol || "?"}`,
      "",
      input.details,
      "",
      "Adapter",
      "  ATI: ELM327 v1.4b",
      "  Time for a setting (fastest / middle / slowest): 15 / 16 / 17 ms",
      "",
      "Addresses asked, with the setting of the protocol before",
      "  ATSP5 8217F1: asked 2, silent 2, given up after 208 / 212 / 212 ms",
    ].join("\n");
    return { name: "caruspex-check-2026-12-30.zip", bytes: 48_231, report, lines: 450, early: "" };
  },
  check_lines: ({ from }) => Array.from({ length: Math.max(0, Math.min(200, 450 - from)) }, (_, i) => `${((from + i) * 0.016).toFixed(3).padStart(9)} ${i % 2 ? "< 41 00 BE 3E B8 11" : "> 01 00"}`),
  check_save: () => "caruspex-check-2026-12-30.zip",
  check_send: async () => {
    await new Promise((r) => setTimeout(r, 600));
    const failed = failedSending();
    if (failed) return { state: failed, number: "" };
    return { state: "sent" as const, number: "K7M4-2QX9" };
  },
  check_forget: () => undefined,
  // ?crash in the address shows the crash dialog with a sample report.
  crash_report_pending: () =>
    new URLSearchParams(window.location.search).has("crash")
      ? {
          path: "crash-reports/crash-20261117-081500.txt",
          text: [
            "Caruspex 0.12.0",
            "System: windows x86_64",
            "Thread: caruspex-worker",
            "Where: app/src-tauri/src/worker.rs:1432:9",
            "Message: index out of bounds: the len is 3 but the index is 7, reply <hex>",
            "",
            "Call chain:",
            "   0: std::backtrace::Backtrace::force_capture",
            "   1: caruspex::worker::Worker::poll_tick",
          ].join("\n"),
        }
      : null,
  crash_report_done: () => undefined,
  load_settings: () => {
    const values = { ...DEFAULT_SETTINGS, ...readJson<Partial<AppSettings>>(SETTINGS_KEY, {}) };
    link.logRaw = values.logRaw;
    link.watchFaults = values.watchFaults;
    if (!values.watchFaults) link.watchStarted = false;
    return values;
  },
  save_settings: ({ values }) => {
    writeJson(SETTINGS_KEY, values);
    applyPollInterval(values.pollIntervalMs);
    link.logRaw = values.logRaw;
    link.watchFaults = values.watchFaults;
    if (!values.watchFaults) link.watchStarted = false;
  },
  // The browser preview has no log file.
  write_log: ({ line }) => line,
  save_text_file: ({ suggestedName, content }) => {
    download(suggestedName, content);
    return suggestedName;
  },
  save_pdf: ({ html }) => {
    printHtml(html);
    return null;
  },
  open_text_file: async ({ filters }): Promise<OpenedTextFile | null> => {
    const file = await pickFile(filters);
    if (!file) return null;
    return { path: file.name, content: await file.text() };
  },
  pick_save_path: ({ suggestedName }) => `~/Dokumente/${suggestedName}`,
  pick_open_path: async ({ filters }) => {
    const file = await pickFile(filters);
    if (file) picked.set(file.name, file);
    return file ? file.name : null;
  },
  // A file picked in this session, or a URL of the preview server.
  read_model_file: async ({ path }) => {
    const file = picked.get(path);
    if (file) return file.arrayBuffer();
    const response = await fetch(path);
    if (!response.ok) throw new Error(`${path}: ${response.status}`);
    return response.arrayBuffer();
  },
  garage_load: () => readJson<GarageCar[]>(GARAGE_KEY, []),
  garage_save: ({ cars }) => writeJson(GARAGE_KEY, cars),
  garage_check: () => undefined,
  garage_snapshot: () => undefined,
  // ?damaged in the address shows the notice on the garage page.
  garage_damaged: () => (new URLSearchParams(window.location.search).has("damaged") ? "Caruspex/garage.json.damaged" : null),
  garage_damaged_seen: () => undefined,
  // ?damaged-settings shows the notice at the start.
  settings_damaged: () => (new URLSearchParams(window.location.search).has("damaged-settings") ? "Caruspex/settings.json.damaged" : null),
  settings_damaged_seen: () => undefined,
  ai_state: aiState,
  ai_switch: ({ on }) => {
    ai.on = on;
    emit("ai_along", { ...ai });
    return { ...ai };
  },
  // Everything is in localStorage here, which deleteAllData empties itself.
  calibration_list_curves: ({ carId }) => {
    const map = calCurves.get(carId) ?? new Map();
    const curves = [...map.values()].map((config) => {
      const obs = calObs.get(calKey(carId, config.name)) ?? [];
      return {
        config,
        driveCount: new Set(obs.filter((o) => "drive" in o).map((o) => ("drive" in o ? o.drive : 0))).size,
        observationCount: obs.length,
        activeCount: obs.filter((o) => !o.excluded).length,
        bytesUsed: JSON.stringify(obs).length + JSON.stringify(config).length,
        storeFull: false,
        warnings: [],
      };
    });
    const carBytesUsed = curves.reduce((s, c) => s + c.bytesUsed, 0);
    return { curves, warnings: [], carBytesUsed, storeLimitBytes: 8 * 1024 * 1024, storeFull: false };
  },
  calibration_save_curve: ({ carId, config }) => {
    const clean = { ...config, name: config.name.trim(), rawCapture: config.collect && config.rawCapture };
    if (!clean.name) throw new Error("Curve name must not be empty.");
    let map = calCurves.get(carId);
    if (!map) {
      map = new Map();
      calCurves.set(carId, map);
    }
    map.set(clean.name, clean);
    return clean;
  },
  calibration_delete_curve: ({ carId, curveName }) => {
    calCurves.get(carId)?.delete(curveName);
    calObs.delete(calKey(carId, curveName));
  },
  calibration_set_switches: ({ carId, curveName, collect, rawCapture }) => {
    const cfg = calCurves.get(carId)?.get(curveName);
    if (!cfg) throw new Error("Curve not found.");
    const updated = { ...cfg, collect, rawCapture: collect && rawCapture };
    calCurves.get(carId)?.set(curveName, updated);
    return updated;
  },
  calibration_list_observations: ({ carId, curveName }) => ({
    observations: [...(calObs.get(calKey(carId, curveName)) ?? [])],
    warnings: [],
  }),
  calibration_set_observation_excluded: ({ carId, curveName, id, excluded }) => {
    const list = calObs.get(calKey(carId, curveName)) ?? [];
    const hit = list.find((o) => o.id === id);
    if (hit) hit.excluded = excluded;
    return !!hit;
  },
  calibration_delete_observation: ({ carId, curveName, id }) => {
    const list = calObs.get(calKey(carId, curveName)) ?? [];
    const next = list.filter((o) => o.id !== id);
    calObs.set(calKey(carId, curveName), next);
    return next.length !== list.length;
  },
  calibration_clear_observations: ({ carId, curveName }) => {
    calObs.set(calKey(carId, curveName), []);
  },
  calibration_export: ({ carId, curveName, format }) => {
    const cfg = calCurves.get(carId)?.get(curveName);
    const list = calObs.get(calKey(carId, curveName)) ?? [];
    if (format === "jsonl") return list.map((o) => JSON.stringify(o)).join("\n") + (list.length ? "\n" : "");
    return JSON.stringify({ format: "caruspex-calibration-v1", curve: cfg, observations: list }, null, 2);
  },
  calibration_live_status: ({ carId, curveName }) => ({
    connected: false,
    simulated: true,
    collecting: false,
    currentX: null,
    steady: false,
    remainingS: 5,
    medianX: null,
    sdX: null,
    sampleCount: 0,
    stepSession: calStepSession && calStepSession.car === carId && calStepSession.curveName === curveName ? calStepSession : null,
  }),
  calibration_step_start: ({ carId, curveName }) => {
    calStepSession = { car: carId, curveName, xStart: null, xStartSigma: null, stepsRecorded: 0 };
    return calStepSession;
  },
  calibration_step_capture_start: ({ carId, curveName }) => {
    calStepSession = { car: carId, curveName, xStart: 50, xStartSigma: 0.1, stepsRecorded: calStepSession?.stepsRecorded ?? 0 };
    return calStepSession;
  },
  calibration_step_record: ({ carId, curveName, deltaObs, deltaUnit, fullYObs }) => {
    const start = calStepSession?.xStart ?? 50;
    const end = start + 10;
    const obs: CalibrationObservation = {
      id: "rel-" + calSeq++,
      excluded: false,
      type: "relative",
      xStart: start,
      xEnd: end,
      deltaObs,
      xUnit: "%",
      deltaUnit,
    };
    const anchor: CalibrationObservation | undefined =
      fullYObs !== undefined && fullYObs !== null
        ? { id: "abs-" + calSeq++, excluded: false, type: "absolute", x: end, yObs: fullYObs, xUnit: "%" }
        : undefined;
    const k = calKey(carId, curveName);
    calObs.set(k, [...(calObs.get(k) ?? []), obs, ...(anchor ? [anchor] : [])]);
    calStepSession = { car: carId, curveName, xStart: end, xStartSigma: 0.1, stepsRecorded: (calStepSession?.stepsRecorded ?? 0) + 1 };
    return { observation: obs, ...(anchor ? { anchor } : {}), session: calStepSession };
  },
  calibration_step_finish: () => {
    calStepSession = null;
  },
  calibration_record_anchor: ({ carId, curveName, yObs }) => {
    const obs: CalibrationObservation = {
      id: "abs-" + calSeq++,
      excluded: false,
      type: "absolute",
      x: 50,
      yObs,
    };
    const k = calKey(carId, curveName);
    calObs.set(k, [...(calObs.get(k) ?? []), obs]);
    return obs;
  },
  delete_all_data: () => {
    calCurves.clear();
    calObs.clear();
    calStepSession = null;
    return [];
  },
};
