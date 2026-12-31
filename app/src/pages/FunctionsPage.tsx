// What the control units of the car can do, and what Caruspex can do with
// them. Every state comes from the table in the backend that the drivers take
// their locks from (caruspex_protocols::functions); this page only words it.
import { useEffect, useMemo, useState } from "react";
import { call } from "../api";
import type { FunctionRow, FunctionUnit, FunctionWay } from "../api";
import { Icon, type IconName } from "../components/Icon";
import { Button, Card, Note, Page, PageHeader, Pill, Progress, Select } from "../components/ui";
import { leftToRight, t, translator } from "../i18n";
import { useBackendEvent } from "../lib/hooks";
import { kklOnlyReads } from "../lib/platform";
import { unitName } from "../lib/unitFaults";
import { navigate } from "../shell/nav";
import { PAGES, type PageId } from "../shell/pages";
import { onlyReadsNote, useOverKkl } from "../state/kLine";
import { useSession } from "../state/session";
import { AUTO_FAMILY, searchUnits } from "../state/unitSearch";
import { pageFor } from "./functions/pageFor";
import "./FunctionsPage.css";

const tr = translator("caruspex::FunctionsPage");
const te = translator("caruspex::EcuPage");
const MW = "caruspex::MainWindow";

const ENGINE = 0; // EcuKind.Engine

const NAMES: Record<FunctionRow["function"], { name: () => string; icon: IconName; what?: () => string }> = {
  identify: { name: () => tr("Kennung lesen"), icon: "tag", what: () => tr("Welches Teil verbaut ist und welche Software darauf läuft.") },
  faults: { name: () => tr("Fehler lesen"), icon: "alert" },
  clear: { name: () => tr("Fehler löschen"), icon: "trash" },
  measure: { name: () => tr("Messwerte"), icon: "activity" },
  basic: { name: () => tr("Grundeinstellung"), icon: "throttle", what: () => throttleText() },
  output: { name: () => tr("Stellgliedtest"), icon: "zap", what: () => tr("Schaltet Bauteile kurz ein, damit du hörst, ob sie arbeiten.") },
};

const throttleText = () => tr("Drosselklappe neu anlernen, zum Beispiel nach dem Reinigen. Nur bei Motoren mit elektrischer Drosselklappe.");

const REASONS: Record<Exclude<FunctionRow["why"], "">, () => string> = {
  "single-bytes": () => tr("Ein ELM327 kann keine einzelnen Bytes senden. Dafür braucht es einen OBDLink oder ein KKL-Kabel."),
  "needs-kkl": () => tr("Dieses Steuergerät hängt an der K-Leitung. Dafür braucht es ein KKL-Kabel."),
  "needs-adapter": () => tr("Dieses Kabel erreicht nur Steuergeräte an der K-Leitung. Dafür braucht es einen OBD-Adapter."),
  "no-obd": () => tr("Dieses Auto beantwortet OBD nicht über das Netzwerkkabel. Dafür braucht es einen OBD-Adapter."),
  "obdlink-reads": () => tr("Über einen OBDLink liest Caruspex hier nur. Für mehr braucht es ein KKL-Kabel."),
  "tp20-reads": () => tr("Über diesen Adapter liest Caruspex hier nur. Zum Löschen braucht es ein CAN-Interface."),
  "phone-reads": onlyReadsNote,
  "bmw-cable": () => tr("Dafür braucht es ein K+DCAN-Kabel oder ein KKL-Kabel."),
  "engine-values-only": () => tr("Caruspex zeigt Messwerte bisher nur vom Motor."),
  "values-unknown": () => tr("Welcher Wert was bedeutet, veröffentlicht der Hersteller nicht."),
  "no-safe-way": () => tr("Dieses Steuergerät spricht KWP2000. Dafür ist noch kein sicherer Weg belegt."),
};

// What the unit is spoken to in, as the other pages call it.
const WAYS: Record<FunctionWay, string> = {
  obd: "OBD",
  uds: "UDS",
  tp20: "TP 2.0",
  kwp1281: "KWP1281",
  kwp2000: "KWP2000",
  bmw: "K-Line",
  j1939: "J1939",
};

function portName(port: string): string {
  switch (port) {
    case "elm327": return "ELM327";
    case "obdlink":
    case "obdlink-no-can": return "OBDLink";
    case "can": return tr("CAN-Interface");
    case "kkl":
    case "kkl-phone": return tr("KKL-Kabel");
    default: return tr("Netzwerkkabel (ENET)");
  }
}

// Without a connection: the adapters somebody may think of buying or using.
const CHOICES = ["elm327", "obdlink", "can", kklOnlyReads ? "kkl-phone" : "kkl"];

const labelOf = (page: PageId) => PAGES.find((p) => p.id === page)?.label();

function OpenPage({ page }: { page: PageId | null }) {
  // A phone leaves out the pages whose cable it cannot use.
  const label = page && labelOf(page);
  return label ? (
    <Button small icon="chevron-right" className="fn-open" onClick={() => navigate(page)}>
      {label}
    </Button>
  ) : null;
}

function Confirmed({ row }: { row: FunctionRow }) {
  if (row.state === "not-yet") return null;
  const cars = row.confirmed;
  if (cars.length === 0) return <div className="fn-proof">{tr("Bisher nur an einem nachgestellten Auto geprüft.")}</div>;
  const names = cars.slice(0, 2).map((c) => leftToRight(c.adapter ? `${c.car} (${c.adapter})` : c.car));
  return (
    <div className="fn-proof real">
      <Icon name="check-circle" size={13} />
      <span>
        {tr("An einem echten Auto bestätigt: %1", names.join("; "))}
        {cars.length > 2 ? ` ${tr("und %1 weitere", cars.length - 2)}` : ""}
      </span>
    </div>
  );
}

const TONES: Record<FunctionRow["state"], string> = { now: "var(--good)", "other-adapter": "var(--warn)", "not-yet": "var(--text-muted)" };

function stateText(row: FunctionRow, connected: boolean): string {
  if (row.state === "now") return connected ? tr("Geht jetzt") : tr("Geht mit diesem Adapter");
  if (row.state === "other-adapter") return tr("Geht mit diesem Adapter nicht");
  // Whether this engine has a throttle body to adapt is not known.
  return row.why === "no-safe-way" ? tr("Kann Caruspex noch nicht") : tr("Kann das Auto, Caruspex noch nicht");
}

function UnitCard({ unit, rows, connected, overKkl, open }: { unit: Shown; rows: FunctionRow[]; connected: boolean; overKkl: boolean; open: boolean }) {
  const count = (state: FunctionRow["state"]) => rows.filter((r) => r.state === state).length;
  return (
    <details className="card fn-unit" open={open}>
      <summary>
        <Icon name="chevron-right" size={16} className="fn-arrow" />
        <span className="fn-unit-name">{unit.name}</span>
        <span className="hint ltr">{WAYS[unit.way]}</span>
        <span className="spacer" />
        {(["now", "other-adapter", "not-yet"] as const).map((state) =>
          count(state) > 0 ? (
            <Pill key={state} tone={TONES[state]} title={stateText(rows.find((r) => r.state === state)!, connected)}>
              {count(state)}
            </Pill>
          ) : null,
        )}
      </summary>
      <ul className="fn-rows">
        {rows.map((row) => {
          const { name, icon, what: general } = NAMES[row.function];
          const what = unit.way === "obd" && row.function === "identify" ? () => tr("Die Fahrgestellnummer, an der Caruspex dein Auto erkennt.") : general;
          return (
            <li key={row.function} className="fn-row">
              <Icon name={icon} size={18} className="fn-icon" />
              <div className="fn-text">
                <div className="fn-head">
                  <span className="fn-name">{name()}</span>
                  <Pill tone={TONES[row.state]}>{stateText(row, connected)}</Pill>
                </div>
                {what ? <div className="hint">{what()}</div> : null}
                {row.why ? <div className="fn-why">{REASONS[row.why]()}</div> : null}
                <Confirmed row={row} />
              </div>
              {row.state === "not-yet" ? null : <OpenPage page={pageFor(unit, row, unit.port, overKkl)} />}
            </li>
          );
        })}
      </ul>
    </details>
  );
}

interface Shown extends FunctionUnit {
  key: string;
  name: string;
  // What this unit is reached through: a unit of the K-line pages has its own
  // cable, whatever the car is connected with.
  port: string;
}

export default function FunctionsPage() {
  const connected = useSession((s) => s.connected);
  const j1939 = useSession((s) => s.j1939);
  const busy = useSession((s) => s.busy);
  const sessionPort = useSession((s) => s.port);
  const brand = useSession((s) => s.identity?.codeBrand ?? "");
  const year = useSession((s) => s.identity?.year ?? 0);
  const units = useSession((s) => s.udsEcus);
  const others = useSession((s) => s.udsOtherBuses);
  const lineUnits = useSession((s) => s.lineUnits);

  const [choice, setChoice] = useState("elm327");
  const port = connected ? sessionPort : choice;
  const overKkl = useOverKkl();
  const [progress, setProgress] = useState<{ value: number; total: number; name: string } | null>(null);
  const [note, setNote] = useState("");
  const [shown, setShown] = useState<{ unit: Shown; rows: FunctionRow[] }[]>([]);

  const found = useMemo<Shown[]>(() => {
    const list = [...units, ...others].filter((u) => u.way !== "").map(
      (u): Shown => ({
        key: `${u.request}:${u.response}:${u.bus ?? ""}`,
        name: unitName(u),
        way: u.way || "uds",
        // The answer id of these units ends in their address (worker/uds_vag.rs).
        address: u.way && u.way !== "uds" ? u.response & 0xff : null,
        engine: u.kind === ENGINE,
        kind: u.kind,
        port,
      }),
    );
    // Both searches can go through the same adapter and find the same unit.
    const more = lineUnits.filter((u) => !list.some((l) => l.port === u.port && l.way === u.way && l.address === u.address));
    return [...list, ...more.map((u): Shown => ({ ...u, key: `${u.port}:${u.way}:${u.address}` }))];
  }, [units, others, lineUnits, port]);
  const searched = found.length > 0;

  useEffect(() => {
    let stale = false;
    const take = (list: { unit: Shown; rows: FunctionRow[] }[]) => {
      if (!stale) setShown(list.filter((u) => u.rows.length > 0));
    };
    if (searched || j1939) {
      const whole: Shown = j1939
        ? { key: "j1939", name: tr("Steuergeräte im Lkw"), way: "j1939", address: null, engine: true, port }
        : { key: "obd", name: tr("Motor und Abgas"), way: "obd", address: null, engine: true, port };
      // The cable reads the engine as one of the units, not over OBD.
      const all = connected && !overKkl ? [whole, ...found] : found;
      const ports = [...new Set(all.map((u) => u.port))];
      void Promise.all(
        ports.map((p) => {
          const at = all.filter((u) => u.port === p);
          const asked = at.map(({ way, address, engine, kind }) => ({ way, address, engine, kind }));
          return call("unit_functions", { port: p, units: asked }).then((rows) => at.map((unit, i) => ({ unit, rows: rows[i] ?? [] })));
        }),
      ).then((lists) => take(lists.flat()), () => take([]));
    } else {
      void call("expected_functions", { brand, year, port }).then(
        (list) =>
          take(
            list.filter((unit) => !overKkl || unit.way !== "obd").map(({ functions, name, ...unit }) => ({
              unit: { ...unit, key: `${unit.way}:${unit.address}`, name: name || (unit.way === "obd" ? tr("Motor und Abgas") : tr("Andere Steuergeräte")), port },
              rows: functions,
            })),
          ),
        () => take([]),
      );
    }
    return () => {
      stale = true;
    };
  }, [found, searched, connected, overKkl, j1939, port, brand, year]);

  useBackendEvent("uds_scan_started", ({ total }) => {
    setNote("");
    setProgress({ value: 0, total, name: "" });
  });
  useBackendEvent("uds_scan_progress", ({ name, index, total }) => setProgress({ value: index, total, name }));
  useBackendEvent("uds_scan_finished", ({ present, cancelled, note: why, otherBus }) => {
    setProgress(null);
    if (why) setNote(why);
    else if (present === 0 && !cancelled) setNote(te("Kein Steuergerät hat geantwortet. Manche Autos lassen über die Buchse nur das Motorsteuergerät antworten, dann hilft nur die Werkstatt."));
    else if (otherBus) setNote(otherBus);
  });
  useEffect(() => {
    if (!connected) setProgress(null);
  }, [connected]);

  // The address list of the make, or the sweep over the usual ones.
  const search = async () => {
    if (!brand) return void searchUnits(AUTO_FAMILY);
    const [family, lists] = await Promise.all([call("brand_family", { brand }), call("ecu_families")]).catch(() => ["", []] as const);
    void searchUnits(lists.some((f) => f.key === family) ? family : "");
  };

  return (
    <Page className="functions-page">
      <PageHeader
        eyebrow={t(MW, "Werkstatt")}
        title={tr("Funktionen")}
        subtitle={tr("Was die Steuergeräte deines Autos können und was Caruspex damit machen kann.")}
      />

      <Card className="fn-top">
        {connected ? (
          <div className="grow">{tr("Verbunden über: %1", portName(port))}</div>
        ) : (
          <>
            <div className="grow hint">{tr("Nicht verbunden. Wähle deinen Adapter, dann siehst du, was damit gehen würde.")}</div>
            <Select value={choice} options={CHOICES.map((value) => ({ value, label: portName(value) }))} onChange={setChoice} aria-label={t(MW, "Adapter")} />
            <Button variant="primary" icon="plug" onClick={() => navigate("connect")}>
              {t(MW, "Verbinden")}
            </Button>
          </>
        )}
        {connected && !j1939 ? (
          <Button variant={searched ? "default" : "primary"} icon="search" disabled={busy || progress !== null} busy={progress !== null} onClick={() => void search()}>
            {te("Steuergeräte suchen")}
          </Button>
        ) : null}
        {progress ? (
          <Button variant="ghost" onClick={() => void call("cancel_scan")}>
            {te("Abbrechen")}
          </Button>
        ) : null}
      </Card>
      {progress ? (
        <>
          <Progress value={progress.total > 0 ? (100 * progress.value) / progress.total : 0} />
          {progress.name ? <div className="subtle">{te("Frage %1 (%2 von %3)", progress.name, progress.value + 1, progress.total)}</div> : null}
        </>
      ) : null}
      {note ? <Note icon="info">{note}</Note> : null}

      <div>
        <h2 className="section-title">{searched ? tr("Gefundene Steuergeräte") : tr("Das kannst du erwarten")}</h2>
        {searched || j1939 ? null : (
          <div className="hint wrap">
            {shown.length > 1
              ? tr("Nach Marke und Baujahr, nur als Beispiele. Was dein Auto wirklich hat, zeigt die Suche.")
              : tr("Mehr lässt sich über dieses Auto ohne Suche nicht sagen.")}
          </div>
        )}
      </div>
      {shown.map(({ unit, rows }, i) => (
        <UnitCard key={unit.key} unit={unit} rows={rows} connected={connected || unit.port !== port} overKkl={overKkl} open={i === 0} />
      ))}

      <Card title={tr("Anlernen und zurückstellen")} icon="wrench">
        <ul className="fn-rows">
          {(
            [
              ["throttle", throttleText()],
              ["service", tr("Zeigt dir, wie du die Serviceanzeige mit den Tasten im Auto zurückstellst. Caruspex schreibt dabei nichts.")],
              ["kkl", tr("Anpassungswerte lesen und Bauteile prüfen, bei älteren VW, Audi, Seat und Skoda mit KKL-Kabel.")],
            ] as const
          ).map(([page, text]) =>
            labelOf(page) ? (
              <li key={page} className="fn-row">
                <Icon name={PAGES.find((p) => p.id === page)!.icon} size={18} className="fn-icon" />
                <div className="fn-text hint">{text}</div>
                <OpenPage page={page} />
              </li>
            ) : null,
          )}
        </ul>
      </Card>
    </Page>
  );
}
