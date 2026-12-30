// App level commands for the browser preview: settings and the garage live
// in localStorage, files go through the browser's download and file picker.
import type {
  AiState,
  AppSettings,
  CalibrationCar,
  CalibrationCurveConfig,
  CalibrationObservation,
  CalibrationTableChange,
  CalibrationStepSession,
  FileFilter,
  GarageCar,
  OpenedTextFile,
  ProblemReports,
} from "../types";
import { DEFAULT_SETTINGS } from "../types";
import { setCoreLanguage } from "./core";
import { applyPollInterval } from "./session";
import { emit, link, type PartialHandlers } from "./runtime";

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

const sentReports: ProblemReports["sent"] = [];

const calCurves = new Map<string, Map<string, CalibrationCurveConfig>>();
// The table a curve had before one was applied.
const calBackups = new Map<string, [number, number][] | null>();
const calObs = new Map<string, CalibrationObservation[]>();
let calStepSession: CalibrationStepSession | null = null;
let calSeq = 1;
const calKey = (carId: string, name: string) => carId + "::" + name;

type CalTable = [number, number][];
const calApplied = new Map<string, CalTable>();
let calChangeSeq = 0;
const calPending = new Map<string, { finish: () => void }>();

function calPrepare(
  action: "apply" | "restore" | "delete",
  args: { carId: string; car?: CalibrationCar; curveName: string; approved?: { table: CalTable | null } | null },
): CalibrationTableChange {
  const { carId, car, curveName, approved } = args;
  const key = carId + "|" + curveName;
  const before = car?.lookupTables?.[curveName] ?? null;
  const result: CalibrationTableChange = { id: null, conflict: false, before, after: before, copies: {} };
  if (action === "delete" && !calBackups.has(key)) {
    calCurves.get(carId)?.delete(curveName);
    calObs.delete(calKey(carId, curveName));
    return result;
  }
  const after: CalTable | null =
    action === "apply" ? [[0, 0], [50, 35], [95, 95], [100, 100]] : (calBackups.get(key) ?? null);
  result.after = after;
  const edited =
    calBackups.has(key) &&
    before !== null &&
    JSON.stringify(before) !== JSON.stringify(after) &&
    JSON.stringify(before) !== JSON.stringify(calApplied.get(key));
  if (edited) {
    if (!approved || JSON.stringify(approved.table) !== JSON.stringify(before)) {
      result.conflict = true;
      return result;
    }
    let n = 1;
    while (car?.lookupTables?.[curveName + "_saved_" + String(n)]) n += 1;
    result.copies[curveName + "_saved_" + String(n)] = before;
  }
  calChangeSeq += 1;
  const id = "cal-" + String(calChangeSeq);
  result.id = id;
  calPending.set(id, {
    finish: () => {
      if (action === "apply") {
        if (!calBackups.has(key)) calBackups.set(key, before);
        calApplied.set(key, after ?? []);
      } else {
        calBackups.delete(key);
        calApplied.delete(key);
        if (action === "delete") {
          calCurves.get(carId)?.delete(curveName);
          calObs.delete(calKey(carId, curveName));
        }
      }
    },
  });
  return result;
}

export const appHandlers: PartialHandlers = {
  app_info: () => ({ version: "0.9.0", hasBle: true, accessories: false, platform: "browser", documentsDir: "~/Dokumente" }),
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
  // ?update=1 in the address shows the update button and dialog.
  check_for_update: () =>
    new URLSearchParams(location.search).has("update")
      ? {
          version: "0.10.1",
          url: "https://github.com/SenseiIssei/Caruspex/releases/latest",
          notes: "**Neu**\n- Automatische Updates, signiert und geprüft\n- Kleinere Korrekturen",
          date: "2026-11-20T10:00:00Z",
          canInstall: true,
        }
      : null,
  // Pretends to download for two seconds; the browser preview cannot install.
  install_update: async () => {
    const total = 8 * 1024 * 1024;
    for (let i = 0; i <= 20; i++) {
      emit("update_progress", { received: (total * i) / 20, total });
      await new Promise((r) => setTimeout(r, 100));
    }
    return "page" as const;
  },
  open_url: ({ url }) => {
    window.open(url, "_blank", "noopener");
  },
  // A web page cannot open the settings of the system.
  open_system_settings: () => undefined,
  // ?receiver in the address: with somebody to send to.
  problem_draft: ({ input }) => {
    const { vin: _vin, failed: _failed, details, ...rest } = input;
    const known = Object.entries(rest).filter(([, value]) => value !== "" && value !== 0);
    const trace = ["1.20 = connect (serial)", "1.31 > ATRV -> 12.4V", "3.90 > 01 00 -> SEARCHING... | UNABLE TO CONNECT"];
    const report = {
      format: "caruspex-report",
      version: 2,
      app: "0.9.0",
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
    sentReports.unshift({ number: "K7M4-2QX9", when: Math.floor(Date.now() / 1000), title: "The adapter does not answer." });
    return { state: "sent" as const, number: "K7M4-2QX9" };
  },
  problem_retry: () => undefined,
  problem_reports: () => ({ receiver: new URLSearchParams(location.search).has("receiver"), waiting: [], sent: [...sentReports] }),
  problem_forget: () => {
    sentReports.length = 0;
  },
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
  garage_save: ({ cars, calibrationChange }) => {
    if (!calibrationChange) {
      writeJson(GARAGE_KEY, cars);
      return;
    }
    const pending = calPending.get(calibrationChange.id);
    if (!pending) throw new Error("This calibration change is no longer waiting.");
    writeJson(GARAGE_KEY, cars);
    pending.finish();
    calPending.delete(calibrationChange.id);
  },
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
  calibration_delete_curve: (args) => calPrepare("delete", args),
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
  calibration_step_record: ({ carId, curveName, deltaObs, deltaUnit }) => {
    const start = calStepSession?.xStart ?? 50;
    const end = start + 10;
    const obs: CalibrationObservation = {
      id: "step-" + calSeq++,
      excluded: false,
      type: "step",
      xStart: start,
      xEnd: end,
      deltaObs,
      sigma: 0.1,
      xUnit: "%",
      deltaUnit,
    };
    const k = calKey(carId, curveName);
    calObs.set(k, [...(calObs.get(k) ?? []), obs]);
    calStepSession = { car: carId, curveName, xStart: end, xStartSigma: 0.1, stepsRecorded: (calStepSession?.stepsRecorded ?? 0) + 1 };
    return { observation: obs, session: calStepSession };
  },
  calibration_step_finish: () => {
    calStepSession = null;
  },
  calibration_set_fit: ({ carId, curveName, fit }) => {
    const byCar = calCurves.get(carId);
    const cur = byCar?.get(curveName);
    if (!cur || !byCar) throw new Error(`Curve ${curveName} not found`);
    const next = { ...cur, fit };
    byCar.set(curveName, next);
    return next;
  },
  calibration_fit_state: ({ carId, car, curveName }) => {
    const cur = calCurves.get(carId)?.get(curveName);
    const backup = calBackups.get(carId + "|" + curveName);
    return {
      fit: Boolean(cur?.fit),
      availableMethods: ["integrated_rate", "reference_line"],
      activeTable: car?.lookupTables?.[curveName] ?? null,
      hasPreviousTable: backup !== undefined,
      previousHadTable: Boolean(backup),
      proposal: null,
      lastError: null,
    };
  },
  calibration_calculate_now: ({ carId, car, curveName }) => {
    const cur = calCurves.get(carId)?.get(curveName);
    const backup = calBackups.get(carId + "|" + curveName);
    const table: [number, number][] = [[0, 0], [50, 35], [95, 95], [100, 100]];
    return {
      fit: Boolean(cur?.fit),
      availableMethods: ["integrated_rate", "reference_line"],
      activeTable: car?.lookupTables?.[curveName] ?? null,
      hasPreviousTable: backup !== undefined,
      previousHadTable: Boolean(backup),
      proposal: {
        methodUsed: "integrated_rate",
        table,
        curvePoints: [
          { x: 0, y: 0, sdY: 0, visited: true },
          { x: 50, y: 35, sdY: 1, visited: true },
          { x: 95, y: 95, sdY: 0.5, visited: true },
          { x: 100, y: 100, sdY: 0, visited: false },
        ],
        reliability: {
          score: 78,
          coverageFactor: 0.9,
          precisionFactor: 0.9,
          repeatFactor: 0.95,
          visitedFraction: 0.9,
          bottomGap: 0.02,
          topGap: 0.02,
          largestInteriorGap: 0.02,
          uncertainty: 0.03,
          repeatedFraction: 0.8,
          fillChains: 3,
        },
        estimatedCapacity: 130,
        capacitySd: 2.5,
        capacityDisagreement: null,
        chi2PerDof: 1.2,
        rms: 0.8,
        visited: [[5, 92]],
        trustedRange: [0, 95],
        sameUnit: true,
        warnings: [],
        observationCount: 12,
      },
      lastError: null,
    };
  },
  calibration_apply_proposal: (args) => calPrepare("apply", args),
  calibration_discard_proposal: ({ carId, car, curveName }) => ({
    fit: Boolean(calCurves.get(carId)?.get(curveName)?.fit),
    availableMethods: ["integrated_rate"],
    activeTable: car?.lookupTables?.[curveName] ?? null,
    hasPreviousTable: calBackups.has(carId + "|" + curveName),
    previousHadTable: Boolean(calBackups.get(carId + "|" + curveName)),
    proposal: null,
    lastError: null,
  }),
  calibration_rollback_table: (args) => calPrepare("restore", args),
  calibration_cancel_table_change: ({ change }) => {
    calPending.delete(change.id);
  },
  calibration_record_anchor: ({ carId, curveName, yObs }) => {
    const obs: CalibrationObservation = {
      id: "anc-" + calSeq++,
      excluded: false,
      type: "anchor",
      x: 50,
      yObs,
      sigma: 0.1,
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
