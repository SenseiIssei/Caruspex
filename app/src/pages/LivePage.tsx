// Live values (LivePage.cpp): everything the control unit measures, grouped
// by area, with the manufacturer values of the built-in packs, the OBDb packs
// that fit the detected car and the user's own Torque CSV values below. Tick values on the left, start at the top;
// the chart shows every curve as a share of its own range, the table the
// current readings, and the recording can be saved as CSV.
import { Suspense, lazy, memo, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { call } from "../api";
import type { CustomRow, LiveRow, PidInfo, PidPackInfo } from "../api";
import { KklSource } from "../components/KklSource";
import { SeriesStore, TimeSeriesChart } from "../components/charts/TimeSeriesChart";
import { Icon } from "../components/Icon";
import { Modal } from "../components/Modal";
import { toast } from "../components/Toast";
import { Term, TermStrip } from "../components/Term";
import { Button, Card, Check, Page, PageHeader, TextInput, cx } from "../components/ui";
import { leftToRight, localeNumber, t, translator } from "../i18n";
import type { TermId } from "../lib/glossary";
import { useAppEvent, useBackendEvent, usePageActive } from "../lib/hooks";
import { outside, type Limit } from "../lib/limits";
import { LiveStats } from "../lib/liveStats";
import { pidListCsv } from "../lib/pidList";
import { ReadingTime } from "../lib/readingTime";
import { demoClockOn } from "../lib/demoClockFlag";
import { notANumber } from "../lib/ownText";
import { SampleLog } from "../lib/sampleLog";
import { fromShown, limitQuantity, shownText, shownUnit, tooMuch, toShown, turned, useUnits } from "../lib/units";
import { navigate } from "../shell/nav";
import { carSettingRows, isCarSettingKey } from "../state/carSettings";
import { isDerivedKey, type DerivedRow } from "../state/derivedValues";
import { readsAlong, startLive, stopLive, useLiveRun } from "../state/liveRun";
import { isOff, loadImported, refOf, switchAll, toOffer, useImported, useOwnValues } from "../state/ownValues";
import { hasLimits, setLimit, setLimitSound, useLimits, useLimitSound } from "../state/liveLimits";
import { lookBack, useLookBack } from "../state/lookBack";
import { session, useSession, useSettings } from "../state/session";
import { qtFilters, saveReadings, stamp } from "./measure";
import { J1939LivePage } from "../components/J1939";
import "./LivePage.css";

const tr = translator("caruspex::LivePage");
const tl = translator("caruspex::LookBack");
// Only opens on a tap.
const ValueDialog = lazy(() => import("./live/ValueDialog"));

// The fuel trims carry their explanation: short term PIDs 06 and 08, long
// term 07 and 09 (banks 1 and 2).
function trimTerm(pid: number): TermId | null {
  if (pid === 0x06 || pid === 0x08) return "stft";
  if (pid === 0x07 || pid === 0x09) return "ltft";
  return null;
}

interface ListItem {
  kind: "head" | "note" | "pid" | "custom";
  key: number;
  label: string;
  tooltip?: string;
  // Asks a control unit that can set off the alarm of this car.
  alarm?: boolean;
  // User-imported custom value that can be removed individually.
  removable?: boolean;
  // Header of the user-imported custom values section (offers Clear list).
  clearable?: boolean;
  // A pack or imported value, and at a header all of its section.
  row?: CustomRow;
  rows?: CustomRow[];
}

// The newest reading per value for the table, filled by the page and drawn
// by LiveTable a few times a second.
interface TableSource {
  rows: Map<number, LiveRow>;
  stats: LiveStats;
  dirty: boolean;
  // Set by the table while it is on screen: draw now (after clearing).
  redraw: (() => void) | null;
}

const shown = (value: number | undefined, row: LiveRow) =>
  value === undefined ? "" : <span className="ltr live-value">{tooMuch(value, row.unit) ?? localeNumber(toShown(value, row.unit, row.name), 2)}</span>;

// A limit is kept in the unit of the car and shown in the one of the user;
// this is the text of its field, with a dot as the field reads it.
const limitNumber = (limit: number, row: LiveRow) => String(Number(toShown(limit, row.unit, row.name).toFixed(2)));

// The two ends as they are on screen, and back.
const sides = ({ low, high }: Limit, row: LiveRow): Limit => (turned(row.unit) ? { low: high, high: low } : { low, high });

function limitText(limit: Limit | undefined, row: LiveRow): string {
  if (!limit) return tr("Warnschwelle setzen");
  const { low, high } = sides(limit, row);
  const parts = [
    low === undefined ? "" : leftToRight(`< ${limitQuantity(low, row.unit, row.name)}`),
    high === undefined ? "" : leftToRight(`> ${limitQuantity(high, row.unit, row.name)}`),
  ];
  return tr("Warnt bei %1", parts.filter(Boolean).join(", "));
}

// One row of the table: only rows with a new reading are drawn again.
const LiveTableRow = memo(function LiveTableRow({
  row,
  min,
  mean,
  max,
  limit,
  onLimit,
}: {
  row: LiveRow;
  min?: number;
  mean?: number;
  max?: number;
  limit?: Limit;
  onLimit: (row: LiveRow) => void;
}) {
  useUnits();
  if (turned(row.unit)) [min, max] = [max, min];
  const term = trimTerm(row.pid);
  const over = !!limit && !row.text && outside(row.value, limit) !== null;
  return (
    <tr className="fade-in">
      <td>
        {term ? <Term id={term}>{row.name}</Term> : row.name}
        {row.session ? (
          <span
            className="live-session"
            title={tr("Das Steuergerät ist zum Lesen dieses Werts in der erweiterten Diagnosesitzung. Es wird nur gelesen; Caruspex schaltet es zurück, sobald der Wert nicht mehr abgefragt wird.")}
          >
            {tr("Sitzung 03")}
          </span>
        ) : null}
        <KklSource pid={row.pid} />
        {row.reason ? <div className="live-reason muted">{row.reason}</div> : null}
      </td>
      <td className={cx("num", (row.warn || over) && "warn")} title={row.reason || row.text || undefined}>
        <span className="ltr live-value">{row.text ? shownText(row.text, row.unit) : tooMuch(row.value, row.unit) ?? localeNumber(toShown(row.value, row.unit, row.name), 2)}</span>
      </td>
      <td className="muted"><span className="ltr">{shownUnit(row.unit, row.name)}</span></td>
      <td className="num muted">{shown(min, row)}</td>
      <td className="num muted">{shown(mean, row)}</td>
      <td className="num muted">{shown(max, row)}</td>
      <td className="live-limit-cell">
        {row.text ? null : (
          <button
            type="button"
            className={cx("live-limit", limit && "on")}
            title={limitText(limit, row)}
            aria-label={`${row.name}: ${limitText(limit, row)}`}
            onClick={() => onLimit(row)}
          >
            <Icon name="alert" size={15} />
          </button>
        )}
      </td>
    </tr>
  );
});

// The limits of one value. An empty field means no limit on that side.
function LimitDialog({ row, limit, onClose }: { row: LiveRow; limit?: Limit; onClose: () => void }) {
  const set = sides(limit ?? {}, row);
  const [low, setLow] = useState(set.low === undefined ? "" : limitNumber(set.low, row));
  const [high, setHigh] = useState(set.high === undefined ? "" : limitNumber(set.high, row));
  const parse = (text: string): number | undefined => (text.trim() === "" ? undefined : Number(text.trim().replace(",", ".")));
  const from = parse(low);
  const to = parse(high);
  const wrong = [from, to].some((v) => v !== undefined && !Number.isFinite(v)) || (from !== undefined && to !== undefined && from >= to);
  const unit = row.unit ? ` (${leftToRight(shownUnit(row.unit, row.name))})` : "";
  const kept = (v: number | undefined) => (v === undefined ? undefined : fromShown(v, row.unit, row.name));
  return (
    <Modal
      small
      title={tr("Warnschwelle: %1", row.name)}
      icon="alert"
      onClose={onClose}
      footer={
        <>
          {limit ? (
            <Button
              onClick={() => {
                setLimit(row.pid, null);
                onClose();
              }}
            >
              {tr("Entfernen")}
            </Button>
          ) : null}
          <Button
            variant="primary"
            disabled={wrong}
            onClick={() => {
              setLimit(row.pid, sides({ low: kept(from), high: kept(to) }, row));
              onClose();
            }}
          >
            {tr("Übernehmen")}
          </Button>
        </>
      }
    >
      <div className="live-limit-form">
        <label>
          {tr("Warnen unter")}
          {unit}
          <TextInput value={low} onChange={setLow} inputMode="decimal" />
        </label>
        <label>
          {tr("Warnen über")}
          {unit}
          <TextInput value={high} onChange={setHigh} inputMode="decimal" />
        </label>
      </div>
      <p className={wrong ? "live-limit-wrong" : "hint"}>
        {wrong
          ? tr("Bitte Zahlen eintragen, die untere kleiner als die obere.")
          : tr("Ein leeres Feld heißt: keine Grenze. Gewarnt wird, solange der Wert gemessen wird, auch im Fahrmodus.")}
      </p>
    </Modal>
  );
}

// The current readings. Its own component, so the long list of values beside
// it is not drawn again with every update.
const LiveTable = memo(function LiveTable({ source }: { source: TableSource }) {
  const active = usePageActive();
  const limits = useLimits();
  const [editing, setEditing] = useState<LiveRow | null>(null);
  const [, setVersion] = useState(0);
  // The table follows the values a few times a second while on screen.
  useEffect(() => {
    if (!active) return;
    const redraw = () => setVersion((v) => v + 1);
    source.redraw = redraw;
    redraw();
    const id = setInterval(() => {
      if (!source.dirty) return;
      source.dirty = false;
      redraw();
    }, 250);
    return () => {
      clearInterval(id);
      source.redraw = null;
    };
  }, [active, source]);
  // The map keeps arrival order.
  const rows = [...source.rows.values()];
  return (
    <div className="table-wrap live-table">
      <table className="table">
        <thead>
          <tr>
            <th>{tr("Messwert")}</th>
            <th className="num">{tr("Wert")}</th>
            <th>{tr("Einheit")}</th>
            <th className="num">{tr("Min")}</th>
            <th className="num">{tr("Mittel")}</th>
            <th className="num">{tr("Max")}</th>
            <th aria-label={tr("Warnschwelle setzen")} />
          </tr>
        </thead>
        <tbody>
          {rows.map((row) => {
            const stat = source.stats.get(row.pid);
            return (
              <LiveTableRow
                key={row.pid}
                row={row}
                min={stat?.min}
                mean={stat?.mean}
                max={stat?.max}
                limit={limits[row.pid]}
                onLimit={setEditing}
              />
            );
          })}
        </tbody>
      </table>
      {/* Outside the page: its slot is transformed, which would push the dialog down by the title bar. */}
      {editing
        ? createPortal(
            <LimitDialog key={editing.pid} row={editing} limit={limits[editing.pid]} onClose={() => setEditing(null)} />,
            document.body,
          )
        : null}
    </div>
  );
});

// A truck sends its values by itself: its own page that listens.
export default function LivePage() {
  const truck = useSession((s) => s.j1939);
  return truck ? <J1939LivePage /> : <CarLivePage />;
}

function CarLivePage() {
  const connected = useSession((s) => s.connected);
  const settings = useSettings();

  const [table, setTable] = useState<PidInfo[]>([]);
  const [packs, setPacks] = useState<PidPackInfo[]>([]);
  // The OBDb packs that fit the detected car, offered below the built-in ones.
  const [carPacks, setCarPacks] = useState<PidPackInfo[]>([]);
  const identity = useSession((s) => s.identity);
  // Only the K-line is slow enough to mention: ISO 9141-2, ISO 14230 (KWP2000) and KWP1281.
  const onKLine = useSession((s) => s.connected && /9141|14230|KWP|K-Line/i.test(s.protocol));
  const userPids = useImported();
  const [own, setOwn] = useOwnValues();
  const [derivedCatalog, setDerivedCatalog] = useState<(() => DerivedRow[]) | null>(null);
  useEffect(() => {
    void import("../state/derivedCatalog").then((m) => setDerivedCatalog(() => m.derivedRows));
  }, []);
  // The backend sends them by the name formulas use.
  const derivedLabels = useMemo(() => new Map((derivedCatalog?.() ?? []).map((r) => [r.key, r.label])), [derivedCatalog]);
  const [adjusting, setAdjusting] = useState<CustomRow | null>(null);
  const [checked, setChecked] = useState<Set<number>>(new Set());
  const offered = useSession((s) => s.supportedPids);
  const supported = useMemo(() => new Set(offered), [offered]);
  const [search, setSearch] = useState("");
  const [record, setRecord] = useState(true);
  const [canExport, setCanExport] = useState(false);
  const lastMinutes = useLookBack();
  const [nothingChosen, setNothingChosen] = useState(false);

  const store = useRef(new SeriesStore()).current;
  const readings = useRef<TableSource>({ rows: new Map(), stats: new LiveStats(), dirty: false, redraw: null }).current;
  const recorded = useRef(new SampleLog()).current;
  const clockStart = useRef<number | null>(null);
  // Demo clock: the chart start is still to be taken from the first reading.
  const chartFromReading = useRef(false);
  const readingTime = useRef(new ReadingTime()).current;
  const listRef = useRef<HTMLDivElement>(null);
  const runningRef = useRef(false);
  const chosen = useRef(new Set<number>());
  const connectedRef = useRef(connected);
  connectedRef.current = connected;
  const recordRef = useRef(record);
  recordRef.current = record;

  // The table and the packs come from the core, the defaults are ticked.
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const [pids, defaults, packList] = await Promise.all([
        call("pid_table"),
        call("default_live_pids"),
        call("pid_packs"),
      ]);
      if (cancelled) return;
      setTable(pids);
      setPacks(packList);
      setChecked(new Set(defaults));
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  const generationId = identity?.generation?.id ?? null;
  const year = identity?.year ?? 0;
  useEffect(() => {
    if (generationId === null) {
      setCarPacks([]);
      return;
    }
    let cancelled = false;
    void call("obdb_packs", { generationId, year }).then((list) => {
      if (!cancelled) setCarPacks(list);
    });
    return () => {
      cancelled = true;
    };
  }, [generationId, year]);

  useEffect(() => {
    store.setWindow(settings.chartWindowSeconds);
  }, [settings.chartWindowSeconds, store]);

  // After a lost link that came back the same values go on, and with them
  // chart and recording.
  const running = useLiveRun("live");
  runningRef.current = running;

  // setConnected(false): stop, empty the table.
  useEffect(() => {
    if (connected) return;
    readings.rows.clear();
    readings.stats.clear();
    readings.dirty = true;
    readings.redraw?.();
  }, [connected, readings]);

  // One entry per PID, grouped by category; then one section per pack and
  // one per imported file.
  const items = useMemo<ListItem[]>(() => {
    const out: ListItem[] = [];
    const byCategory = new Map<number, { name: string; pids: Map<number, PidInfo[]> }>();
    for (const info of table) {
      if (info.pid === 0x00 || info.key >= 0x100000) continue;
      let cat = byCategory.get(info.category);
      if (!cat) {
        cat = { name: info.categoryName, pids: new Map() };
        byCategory.set(info.category, cat);
      }
      const list = cat.pids.get(info.pid) ?? [];
      list.push(info);
      cat.pids.set(info.pid, list);
    }
    for (const category of [...byCategory.keys()].sort((a, b) => a - b)) {
      const cat = byCategory.get(category)!;
      out.push({ kind: "head", key: -1, label: cat.name });
      for (const [pid, values] of cat.pids) {
        const first = values.find((v) => v.sub === 0) ?? values[0]!;
        const label = values.find((v) => v.title)?.title ?? first.name;
        out.push({ kind: "pid", key: pid, label, tooltip: values.length > 1 ? tr.n("%n Werte", values.length) : undefined });
      }
    }
    for (const pack of [...packs, ...carPacks]) {
      const values = toOffer(own, pack.values);
      if (values.length === 0) continue;
      out.push({ kind: "head", key: -1, label: pack.title, rows: values });
      // Packs that only listen: say why their values may stay empty.
      if (pack.listen && pack.description) out.push({ kind: "note", key: -1, label: pack.description });
      if (pack.unconfirmed) out.push({ kind: "note", key: -1, label: pack.unconfirmed });
      if (values.some((v) => v.alarm)) {
        out.push({
          kind: "note",
          key: -1,
          label: tr("Werte mit Warndreieck fragen ein Steuergerät, das bei manchen Autos dieser Marke die Alarmanlage auslösen kann. Sie laufen nur, wenn du sie ankreuzt."),
        });
      }
      for (const v of values) {
        out.push({ kind: "custom", key: v.key, label: v.name, row: v, alarm: v.alarm, tooltip: v.source ? tr("Quelle: %1", v.source) : undefined });
      }
    }
    out.push({ kind: "head", key: -1, label: t("caruspex::LivePage", "Berechnete Werte") });
    for (const r of derivedCatalog ? derivedCatalog() : []) {
      const tip = r.note ? "val{" + r.name + "} - " + r.note : "val{" + r.name + "}";
      out.push({ kind: "custom", key: r.key, label: r.label, tooltip: tip });
    }
    out.push({ kind: "head", key: -1, label: t("caruspex::BoardPage", "Einstellungen des Autos") });
    for (const r of carSettingRows()) {
      out.push({ kind: "custom", key: r.key, label: r.name, tooltip: `car{${r.setting}}` });
    }
    if (userPids.length > 0) {
      out.push({ kind: "head", key: -1, label: tr("Eigene Werte"), clearable: true, rows: userPids });
      for (const r of userPids) {
        out.push({
          kind: "custom",
          key: r.key,
          label: r.name,
          row: r,
          alarm: r.alarm,
          removable: true,
          tooltip: `${r.header}  ${r.request}`.trim() || undefined,
        });
        for (const u of r.unclear ?? []) {
          out.push({
            kind: "note",
            key: -1,
            label: `${r.name}: ${tr("%1 passt auf mehrere Werte. Gelesen wird: %2. Nicht gelesen: %3. Schreib in die Formel einen Namen, den nur ein Wert hat.", u.reference, u.used, u.others.join(", "))}`,
          });
        }
      }
    }
    return out;
  }, [table, packs, carPacks, userPids, own, derivedCatalog]);

  // Not to be read: the car lacks it, or the owner has switched it off.
  const unread = (item: ListItem) =>
    item.row ? isOff(own, item.row) : !isCarSettingKey(item.key) && !isDerivedKey(item.key) && supported.size > 0 && !supported.has(item.key);

  // Whatever the vehicle does not support is greyed out and deselected.
  useEffect(() => {
    if (supported.size === 0) return;
    setChecked((prev) => {
      const next = new Set(prev);
      for (const item of items) if (item.kind === "pid" && !supported.has(item.key)) next.delete(item.key);
      return next;
    });
  }, [supported, items]);

  useBackendEvent("custom_imported", ({ rows: imported, errors, unclear }) => {
    if (imported.length > 0) {
      setChecked((prev) => {
        const next = new Set(prev);
        for (const r of imported) if (!r.alarm) next.add(r.key);
        return next;
      });
      requestAnimationFrame(() => {
        const list = listRef.current;
        if (list) list.scrollTop = list.scrollHeight;
      });
    }
    let text = tr.n("%n Wert(e) geladen.", imported.length);
    if (errors.length > 0) text += ` ${tr.n("%n Zeile(n) übersprungen: %1", errors.length, errors.slice(0, 3).join("; "))}`;
    if (unclear) text += ` ${tr("Eine Formel ist nicht eindeutig, siehe Hinweis in der Liste.")}`;
    toast(text, errors.length === 0 && !unclear ? "success" : "warning", 7000);
  });

  useBackendEvent("live_values", ({ rows }) => {
    // Values of one tick were read together and get the same time.
    // Other pages may read more at the same time: that belongs neither in
    // this chart nor in its file.
    const measured = runningRef.current && clockStart.current !== null;
    const takenAt = readingTime.of(rows, undefined, demoClockOn());
    for (const sent of rows) {
      const label = derivedLabels.get(sent.pid);
      const row = label === undefined ? sent : { ...sent, name: label, text: sent.text.trim() ? sent.text : sent.text && "--" };
      readings.rows.set(row.pid, row);
      readings.dirty = true;
      const wrong = notANumber(row);
      // Status values do not belong in the chart; a text chain end goes on to be recorded as its text.
      if ((row.text && !wrong && !row.chained) || !measured || !chosen.current.has(row.pid)) continue;
      // With the demo clock the chart starts at the first reading's time, not
      // on the page clock when the measurement started.
      if (demoClockOn() && chartFromReading.current) {
        clockStart.current = takenAt(row);
        chartFromReading.current = false;
      }
      const seconds = (takenAt(row) - clockStart.current!) / 1000;
      if (seconds < 0) continue; // read before this measurement
      // A text chain end is recorded as its text, and not drawn in the chart.
      if (row.text && row.chained) {
        if (recordRef.current) {
          recorded.push(seconds, row.pid, row.name, NaN, row.unit, row.text);
          if (recorded.length === 1) setCanExport(true);
        }
        continue;
      }
      if (wrong) {
        if (recordRef.current) recorded.push(seconds, row.pid, row.name, NaN, row.unit);
        continue;
      }
      if (!row.reason) readings.stats.add(row.pid, row.value);
      if (recordRef.current) {
        recorded.push(seconds, row.pid, row.name, row.value, row.unit);
        if (recorded.length === 1) setCanExport(true);
      }
      store.add(row.pid, seconds, row.value, row);
    }
  });

  const selected = (kind: "pid" | "custom") =>
    items.filter((i) => i.kind === kind && checked.has(i.key) && !unread(i)).map((i) => i.key);

  const toggleRun = () => {
    if (runningRef.current) {
      void stopLive("live");
      return;
    }
    const pids = selected("pid");
    const custom = selected("custom");
    if (pids.length === 0 && custom.length === 0) {
      setNothingChosen(true);
      return;
    }
    store.clear();
    store.setWindow(settings.chartWindowSeconds);
    clockStart.current = performance.now();
    chartFromReading.current = demoClockOn();
    recorded.clear();
    readings.stats.clear();
    setCanExport(false);
    // One request can bring several values, each with a key of its own.
    chosen.current = new Set([...pids, ...table.filter((i) => pids.includes(i.pid)).map((i) => i.key), ...custom, ...readsAlong()]);
    void startLive("live", pids, { custom });
  };

  const anyLimit = hasLimits(useLimits());
  const limitSound = useLimitSound();
  const resetStats = () => {
    readings.stats.clear();
    readings.redraw?.();
  };

  const toggleFromOutside = () => {
    navigate("live");
    if (connectedRef.current) toggleRun();
  };
  useAppEvent("live:toggle", toggleFromOutside);
  useAppEvent<string>("dev:page", (name) => {
    if (name === "live-run") toggleFromOutside();
  });

  const importValues = async () => {
    const path = await call("pick_open_path", {
      title: tr("Eigene Werte laden"),
      filters: qtFilters(tr("Torque-CSV (*.csv);;Alle Dateien (*)")),
    });
    if (path) await call("import_custom_csv", { path });
  };

  const removeCustomPid = async (key: number) => {
    if (running) return;
    await call("remove_custom_pid", { key });
    await loadImported();
    setChecked((prev) => {
      const next = new Set(prev);
      next.delete(key);
      return next;
    });
  };

  const clearCustomPids = async () => {
    if (running) return;
    await call("clear_custom_pids");
    setChecked((prev) => {
      const next = new Set(prev);
      for (const r of userPids) next.delete(r.key);
      return next;
    });
    await loadImported();
  };

  // Everything this car offers over mode 01, ticked or not.
  const exportPids = async () => {
    try {
      await call("save_text_file", {
        title: tr("Liste der angebotenen Werte speichern"),
        suggestedName: tr("angebotene_werte_%1.csv", stamp()),
        filters: qtFilters(tr("CSV (*.csv)")),
        content: pidListCsv(tr("PID;Bereich;Messwert;Einheit"), new Set(session.get().carPids), table, tr("Unbekannter Wert")),
      });
    } catch {
      toast(`${tr("Fehler")}: ${tr("Datei lässt sich nicht schreiben.")}`, "error", 6000);
    }
  };

  const needle = search.trim().toLowerCase();

  // The list of values only changes with a tick, a search or the table of
  // the car, so it is built once for each of those.
  const list = useMemo(
    () =>
      items.map((item, i) => {
        if (item.kind === "head") {
          if (needle) return null;
          return (
            <div className={cx("live-list-head", item.rows && "clearable")} key={`h${i}`}>
              <span>{item.label}</span>
              {item.rows ? (
                <button type="button" className="live-clear" onClick={() => setOwn(switchAll(own, item.rows!, item.rows!.every((r) => isOff(own, r))))}>
                  {item.rows.every((r) => isOff(own, r)) ? tr("Alle einschalten") : tr("Alle ausschalten")}
                </button>
              ) : null}
              {item.clearable ? (
                <button
                  type="button"
                  className="live-clear"
                  disabled={running}
                  title={tr("Alle gespeicherten eigenen Werte entfernen")}
                  onClick={() => void clearCustomPids()}
                >
                  {tr("Liste leeren")}
                </button>
              ) : null}
            </div>
          );
        }
        if (item.kind === "note") {
          if (needle) return null;
          return (
            <div className="live-list-note" key={`n${i}`}>
              {item.label}
            </div>
          );
        }
        if (needle && !item.label.toLowerCase().includes(needle)) return null;
        const off = unread(item);
        const ref = item.row ? refOf(item.row) : "";
        const chainPid = item.row
          ? Object.entries(own.chains)
              .filter(([target, list]) => /^pid:01[0-9A-Fa-f]{2}$/.test(target) && list.some((st) => st.source === ref && !st.formula))
              .map(([target]) => Number.parseInt(target.slice(6), 16))[0]
          : undefined;
        const standard = item.row && chainPid !== undefined ? { pid: chainPid } : undefined;
        const tags = !item.row
          ? []
          : off
            ? [tr("Ausgeschaltet")]
            : [own.along.includes(ref) ? tr("läuft mit") : "", standard ? `→ ${table.find((p) => p.key === standard.pid)?.name ?? ""}` : ""].filter(Boolean);
        return (
          <div
            key={`${item.kind}${item.key}`}
            className={cx("live-list-item", off && "off")}
            title={off && !item.row ? tr("Dieses Fahrzeug liefert den Wert nicht.") : item.tooltip}
            role="listitem"
          >
            <label className="live-list-check">
              <input
                type="checkbox"
                checked={checked.has(item.key) && !off}
                disabled={off}
                onChange={(e) =>
                  setChecked((prev) => {
                    const next = new Set(prev);
                    if (e.target.checked) next.add(item.key);
                    else next.delete(item.key);
                    return next;
                  })
                }
              />
              {item.alarm ? <Icon name="alert" size={14} className="live-alarm" /> : null}
              <span>{item.label}</span>
              {tags.length > 0 ? <small className="live-tag">{tags.join(" · ")}</small> : null}
            </label>
            {item.row ? (
              <button
                type="button"
                className="live-remove"
                aria-label={tr("%1 einstellen", item.label)}
                title={tr("Abfrage und Standardwert einstellen")}
                onClick={() => setAdjusting(item.row!)}
              >
                <Icon name="sliders" size={14} />
              </button>
            ) : null}
            {item.removable ? (
              <button
                type="button"
                className="live-remove"
                disabled={running}
                aria-label={tr("Eigenen Wert entfernen")}
                title={tr("Eigenen Wert entfernen")}
                onClick={() => void removeCustomPid(item.key)}
              >
                ×
              </button>
            ) : null}
          </div>
        );
      }),
    [items, needle, supported, checked, running, own, table],
  );

  return (
    <Page className="live-page">
      <PageHeader
        eyebrow={tr("Messen")}
        title={tr("Live-Werte")}
        subtitle={tr("Alles, was das Steuergerät laufend misst, nach Bereichen sortiert. Messwerte ankreuzen, dann die Messung starten.")}
      />
      <TermStrip ids={["pid", "ecu", "stft", "ltft"]} />

      <div className="live-bar">
        <Button variant={running ? "danger" : "primary"} icon={running ? "stop" : "play"} disabled={!connected} onClick={toggleRun}>
          {running ? tr("Messung stoppen") : tr("Messung starten")}
        </Button>
        <Button icon="file" title={tr("Messwerte aus einer Torque-CSV-Datei hinzufügen")} onClick={() => void importValues()}>
          {tr("Eigene Werte laden")}
        </Button>
        {canExport || !lastMinutes ? (
          <Button icon="download" disabled={!canExport} onClick={() => void saveReadings(recorded)}>
            {tr("Aufzeichnung speichern")}
          </Button>
        ) : (
          <Button icon="download" title={tl("Caruspex merkt sich bei jeder Messung die letzten Minuten, höchstens zehn.")} onClick={() => void saveReadings(lookBack.last())}>
            {tl("Letzte Minuten speichern")}
          </Button>
        )}
        <Button
          icon="download"
          disabled={!connected || supported.size === 0}
          title={tr("Alle Werte, die dieses Auto über OBD anbietet, als CSV-Liste. Ohne Fahrgestellnummer.")}
          onClick={() => void exportPids()}
        >
          {tr("Werteliste speichern")}
        </Button>
        <Check checked={record} onChange={setRecord}>
          {tr("mitschreiben")}
        </Check>
        <Button icon="refresh" disabled={!running} title={tr("Min, Mittel und Max von vorn beginnen")} onClick={resetStats}>
          {tr("Min/Max zurücksetzen")}
        </Button>
        {anyLimit ? (
          <Check checked={limitSound} onChange={setLimitSound}>
            {tr("Warnton")}
          </Check>
        ) : null}
        {onKLine && (
          <span className="hint live-hint">{tr("Die Werte laufen einzeln über den Bus, daher aktualisiert es auf der K-Line gemächlich.")}</span>
        )}
      </div>

      <Card className="live-chart-card">
        <TimeSeriesChart store={store} xTitle={tr("Sekunden")} yTitle={tr("% Bereich")} height={290} />
      </Card>

      <div className="live-split">
        <div className="live-list-box">
          <TextInput
            value={search}
            onChange={setSearch}
            placeholder={tr("Messwert suchen, z.B. Öl oder Lambda")}
            type="search"
            aria-label={tr("Messwert suchen, z.B. Öl oder Lambda")}
          />
          <div className="live-list card flat" ref={listRef} role="list">
            {list}
          </div>
        </div>

        <LiveTable source={readings} />
      </div>

      {adjusting ? (
        <Suspense fallback={null}>
          <ValueDialog
            row={adjusting}
            pack={[...packs, ...carPacks].find((p) => p.id === adjusting.pack)?.values}
            table={table}
            values={own}
            onChange={setOwn}
            onClose={() => setAdjusting(null)}
          />
        </Suspense>
      ) : null}
      {nothingChosen ? (
        <Modal
          small
          title={tr("Nichts ausgewählt")}
          icon="info"
          onClose={() => setNothingChosen(false)}
          footer={
            <Button variant="primary" onClick={() => setNothingChosen(false)}>
              OK
            </Button>
          }
        >
          {tr("Mindestens einen Messwert ankreuzen.")}
        </Modal>
      ) : null}
    </Page>
  );
}
