// What the page of all control units keeps from a search, also while its code
// is not loaded: the page loads when it is opened (EcuGate.tsx), this small
// part is there from the start. It saves a finished search to the Garage, also
// when "read all" or the automatic reading searches without opening the page,
// and keeps what the search showed, so the page shows it when it opens later.
import { carValue } from "../../state/carAccess";
import type { Events, UdsEcuRow } from "../../api";
import { on } from "../../api";
import { toast } from "../../components/Toast";
import { translator } from "../../i18n";
import { createStore, onApp } from "../../lib/store";
import { scanBus, unreadText, unreadUnits } from "../../lib/unitFaults";
import { navigate } from "../../shell/nav";
import { findCar } from "../../state/garage";
import { readAllStore } from "../../state/readAll";
import { addScan, scanNews, scanUnit } from "../../state/scans";
import { session } from "../../state/session";
import { searchUnits } from "../../state/unitSearch";
import { shortDateTime } from "../garage/shared";

const tr = translator("caruspex::EcuPage");

type UnitTimes = Events["uds_unit_times"];

export interface EcuRecord {
  // In the order they answered. A unit is its request and its answer id:
  // the BMW units all share the request 6F1.
  rows: UdsEcuRow[];
  selected: string | null;
  running: boolean;
  progress: { value: number; total: number } | null;
  status: string;
  // Why there is nothing to show after a search; before the first one "".
  emptyText: string;
  // The last search left something out: which button asks the rest.
  left: "" | "uds" | "known";
  // Counts the new connections, so the page forgets its brand list too.
  connections: number;
  // By unitKey(). Kept when a unit is read again, that does not measure anew.
  allTimes: Record<string, UnitTimes>;
}

export const ecuRecord = createStore<EcuRecord>({
  rows: [],
  selected: null,
  running: false,
  progress: null,
  status: "",
  emptyText: "",
  left: "",
  connections: 0,
  allTimes: {},
});

// Whether the page itself listens (it is loaded and built).
let pageThere = false;

export function setPageThere(there: boolean): void {
  pageThere = there;
}

function hexId(id: number, extended: boolean): string {
  return id.toString(16).toUpperCase().padStart(extended ? 8 : 3, "0");
}

/** A unit of the list: request and answer id (the BMW units share 6F1) and the
 *  bus, because at a Saab the same ids are another unit on each. */
export function unitKey(r: Pick<UdsEcuRow, "request" | "response" | "bus">): string {
  return `${r.request}:${r.response}:${scanBus(r)}`;
}

// The units of the search that runs, for the Garage.
const found = new Map<string, UdsEcuRow>();

// setConnected(false): whatever ran is over.
let wasConnected = session.get().connected;
session.subscribe(() => {
  const connected = session.get().connected;
  if (wasConnected && !connected) ecuRecord.set({ running: false, progress: null });
  wasConnected = connected;
});

// Another car may be on the line: what the page still shows belongs to the car before.
on("connected", ({ again }) => {
  if (again) return;
  ecuRecord.set((r) => ({ rows: [], selected: null, status: "", emptyText: "", left: "", allTimes: {}, connections: r.connections + 1 }));
});

on("uds_scan_started", ({ total, generic }) => {
  found.clear();
  ecuRecord.set({
    running: true,
    allTimes: {},
    left: "",
    rows: [],
    selected: null,
    emptyText: tr("Suche läuft ..."),
    progress: { value: 0, total },
    status: generic ? tr("Durchsucht %1 Adressen. Das dauert ein, zwei Minuten.", total) : tr("Fragt %1 bekannte Steuergeräte.", total),
  });
});

on("uds_scan_progress", ({ name, index, total }) => {
  ecuRecord.set({ progress: { value: index, total }, status: tr("Frage %1 (%2 von %3)", name, index + 1, total) });
});

on("uds_ecu_result", ({ row }) => {
  found.set(unitKey(row), row);
  ecuRecord.set((r) => {
    const at = r.rows.findIndex((x) => unitKey(x) === unitKey(row));
    const rows = at < 0 ? [...r.rows, row] : r.rows.map((x, i) => (i === at ? row : x));
    // The first unit that answers is shown; later ones only join the list.
    return { rows, selected: r.selected === null ? unitKey(row) : r.selected };
  });
});

on("uds_unit_times", (times) => ecuRecord.set((r) => ({ allTimes: { ...r.allTimes, [unitKey(times)]: times } })));

on("uds_scan_finished", ({ present, withFaults, cancelled, note, notAsked, reason, otherBus: rest, left: leftOutNow }) => {
  ecuRecord.set({ running: false, left: leftOutNow ?? "", progress: null });
  if (note) {
    ecuRecord.set({ status: note, emptyText: note });
    return;
  }
  let text = tr("%1 Steuergeräte gefunden, %2 davon mit Fehlern.", present, withFaults);
  // A new car read by itself makes way for another page: nobody cancelled it.
  const goesOn = cancelled && readAllStore.get().madeWay;
  if (cancelled) text += ` ${goesOn ? tr("Geht von selbst weiter.") : tr("Abgebrochen.")}`;
  if (present === 0) {
    text = tr(
      "Kein Steuergerät hat geantwortet. Manche Autos lassen über die Buchse nur das Motorsteuergerät antworten, dann hilft nur die Werkstatt.",
    );
    ecuRecord.set({ emptyText: text });
  }
  // "0 with faults" must not speak for a unit that kept its memory to itself.
  const unread = unreadText(unreadUnits([...found.values()]));
  if (unread) text += ` ${unread}`;
  // The count alone would read as if every unit had been asked.
  if (notAsked) text += ` ${tr("Nicht gefragte Steuergeräte: %1. %2", notAsked, reason ?? "")}`;
  for (const u of session.get().udsLeftOut) text += ` ${tr("Nicht abgefragt: %1 (%2)", u.name, hexId(u.request, false))}.`;
  if (!cancelled) {
    const { carId, vin } = session.get();
    const car = carId || vin;
    const units = [...found.values()].map(scanUnit);
    const news = scanNews(carValue("Scans", findCar(car)) ?? [], units);
    if (news) {
      text += ` ${tr("Seit dem Suchlauf vom %1: %2 Fehlercodes neu, %3 weg. Der Vergleich steht in der Garage.", shortDateTime(news.when), news.added, news.gone)}`;
    }
    addScan(car, units);
  }
  found.clear();
  ecuRecord.set({ status: rest ? `${text} ${rest}` : text });
  if (!goesOn) toast(text, withFaults > 0 || unread || notAsked ? "warning" : "success");
});

on("uds_left_out_result", ({ request, name, present }) => {
  // The line under the bar still says that it was not asked.
  ecuRecord.set(present ? { status: "", selected: String(request) } : { status: "" });
  if (!present && !pageThere) toast(tr("%1 hat nicht geantwortet.", name), "info");
});

// "ecus-run" and "ecus-run:<family>" of MainWindow::showPageByName. The page
// does this itself once it is there.
onApp<string>("dev:page", (name) => {
  if (pageThere || !name.startsWith("ecus-run")) return;
  navigate("ecus");
  void searchUnits(name.slice(9));
});
