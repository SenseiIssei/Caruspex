// The traction battery of electric cars and hybrids (EvPage.cpp): health,
// charge, cells and temperatures from the manufacturer values of the
// built-in packs and of the OBDb packs for the detected car, read straight
// from the battery control unit. The source
// of every value is shown next to it.
import { useEffect, useMemo, useRef, useState } from "react";
import { call } from "../api";
import type { CustomRow, PidPackInfo } from "../api";
import { Icon } from "../components/Icon";
import { ScoreRing } from "../components/ScoreRing";
import { StatTile } from "../components/Tiles";
import { KklCannot } from "../components/KklInfo";
import { Button, Card, EmptyState, Page, PageHeader, Select, Value } from "../components/ui";
import { localeNumber, t, translator } from "../i18n";
import { useAppEvent, useBackendEvent, useNewConnection } from "../lib/hooks";
import { quantity, shownUnit, toShown, useUnits } from "../lib/units";
import { navigate } from "../shell/nav";
import { liveRunning, startLive, stopLive, useLiveRun } from "../state/liveRun";
import { kkl, useOverKkl } from "../state/kLine";
import { useSession } from "../state/session";
import { inVolts } from "./ev/battery";
import {
  BATTERY_CELL_SPREAD_KEY,
  BATTERY_CHARGE_KEY,
  BATTERY_HEALTH_KEY,
  BATTERY_POWER_KEY,
  BATTERY_TEMPERATURE_KEY,
} from "../state/derivedValues";
import "./EvPage.css";

const tr = translator("caruspex::EvPage");

// The error is a sentence of its own; here it stands inside another one.
export const withoutStop = (sentence: string): string => sentence.trim().replace(/[.。।]$/, "");

// PidCategory::HybridEv
const HYBRID_EV = 8;

const num = (v: number, decimals: number) => localeNumber(v, decimals);

// The stable name a value is found by ("SOH", "Batt V").
const shortKey = (row: CustomRow) => row.shortNameEn || row.shortName;

const quietKeys = (pack: PidPackInfo | undefined) => (pack?.values ?? []).filter((v) => !v.alarm).map((v) => v.key);

export default function EvPage() {
  useUnits();
  const connected = useSession((s) => s.connected);
  const overKkl = useOverKkl();
  const identity = useSession((s) => s.identity);
  const vin = useSession((s) => s.vin);
  // The pack picked by hand, and for which car: when the link was lost
  // and is back, the car is recognised again, but the choice stays.
  const byHand = useRef({ car: "", pack: "" });
  const [packId, setPackId] = useState("");
  const running = useLiveRun("ev");
  const [status, setStatus] = useState(
    tr(
      "Für Hyundai Kona und Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf und Tesla Model 3 und Y (per Mithören, mit Adapterkabel hinten an der Mittelkonsole, nicht an der Diagnosebuchse). Andere E-Autos lassen sich über eigene Werte auf der Seite Live-Werte ergänzen.",
    ),
  );
  // ShortName -> last value, and key -> what the table shows.
  const [values, setValues] = useState<Map<string, number>>(new Map());
  // The battery values the backend works out from those readings, by key.
  const [battery, setBattery] = useState<Map<number, number>>(new Map());
  const [cells, setCells] = useState<Map<number, string>>(new Map());
  const [refreshed, setRefreshed] = useState(false);
  const connectedRef = useRef(connected);
  connectedRef.current = connected;

  // The built-in battery packs, then the OBDb packs with battery values that
  // fit the detected car.
  const [builtIn, setBuiltIn] = useState<PidPackInfo[]>([]);
  const [carPacks, setCarPacks] = useState<PidPackInfo[]>([]);
  // The ids of the built-in packs made for the detected car.
  const [forCar, setForCar] = useState<string[]>([]);
  useEffect(() => {
    void call("pid_packs").then((list) => {
      const ev = list.filter((p) => p.category === HYBRID_EV);
      setBuiltIn(ev);
      setPackId((current) => current || ev[0]?.id || "");
    });
  }, []);

  const generationId = identity?.generation?.id ?? null;
  const year = identity?.year ?? 0;
  // Without a readable VIN the model has to do: another model never inherits
  // the choice, nor does a car nothing is known about.
  const car = vin || (generationId === null ? "" : `generation ${generationId}`);
  useEffect(() => {
    setForCar([]);
    if (generationId === null) {
      setCarPacks([]);
      return;
    }
    let cancelled = false;
    void Promise.all([call("packs_for_car", { generationId }), call("obdb_packs", { generationId, year })]).then(([ids, list]) => {
      if (cancelled) return;
      setForCar(ids);
      setCarPacks(list.filter((p) => p.category === HYBRID_EV));
    });
    return () => {
      cancelled = true;
    };
  }, [generationId, year]);

  const packs = useMemo(() => [...builtIn, ...carPacks], [builtIn, carPacks]);
  // An OBDb pack leaves with the car it was made for.
  useEffect(() => {
    if (packs.length > 0 && !packs.some((p) => p.id === packId)) setPackId(packs[0]!.id);
  }, [packs, packId]);

  const pack = packs.find((p) => p.id === packId);
  // Values of a unit that can set off the alarm are never read with the rest.
  const alarmKeys = (pack?.values ?? []).filter((v) => v.alarm).map((v) => v.key);
  const packKeys = () => quietKeys(pack);
  const byKey = useMemo(() => new Map((pack?.values ?? []).map((v) => [v.key, v])), [pack]);

  // Preselects the pack that fits the connected car: a built-in one made for
  // the model, else an OBDb pack made for this car. The brand
  // alone is not enough: the values of a Kona are wrong in an i30.
  useEffect(() => {
    if (!identity || packs.length === 0) return;
    if (car && byHand.current.pack && byHand.current.car === car) {
      // An OBDb pack comes a moment after the car.
      if (packs.some((p) => p.id === byHand.current.pack)) choosePack(byHand.current.pack);
      return;
    }
    let best = packs.findIndex((p) => !p.obdb && p.id === forCar[0]);
    if (best < 0) best = packs.findIndex((p) => p.obdb);
    // Else one of our own that names this car, such as the Model S.
    if (best < 0 && carPacks.length > 0) best = packs.indexOf(carPacks[0]!);
    if (best >= 0) {
      const pack = packs[best]!;
      choosePack(pack.id);
      if (pack.obdb) setStatus(tr("Für dieses Auto gibt es Werte aus OBDb: %1. Die Namen der Werte stehen dort auf Englisch.", pack.title));
    }
  }, [identity, packs, forCar]);

  const choosePack = (id: string) => {
    if (id === packId) return;
    setPackId(id);
    setValues(new Map());
    setCells(new Map());
    setBattery(new Map());
    setRefreshed(true);
    if (liveRunning("ev")) {
      const next = packs.find((p) => p.id === id);
      void startPoll(quietKeys(next));
    }
  };

  const startPoll = (keys: number[]) => startLive("ev", [], { custom: keys });

  const readNow = () => {
    setStatus(tr("Lese ..."));
    void call("read_custom", { keys: packKeys() });
  };

  const toggleLive = () => {
    if (liveRunning("ev")) void stopLive("ev");
    else void startPoll(packKeys());
  };

  useAppEvent<string>("dev:page", (name) => {
    if (name !== "ev-run") return;
    navigate("ev");
    if (connectedRef.current) readNow();
  });

  useNewConnection(() => {
    setValues(new Map());
    setCells(new Map());
    setBattery(new Map());
    setRefreshed(false);
  });

  useBackendEvent("live_values", ({ rows }) => {
    const worked = rows.filter((row) =>
      [BATTERY_HEALTH_KEY, BATTERY_POWER_KEY, BATTERY_CELL_SPREAD_KEY, BATTERY_CHARGE_KEY, BATTERY_TEMPERATURE_KEY].includes(row.pid),
    );
    if (worked.length > 0) {
      setBattery((prev) => {
        const next = new Map(prev);
        for (const row of worked) {
          if (!Number.isFinite(row.value) || row.text) next.delete(row.pid);
          else next.set(row.pid, row.value);
        }
        return next;
      });
    }
    const mine = rows.flatMap((row) => {
      const spec = byKey.get(row.pid);
      return spec ? [{ row, key: shortKey(spec) }] : [];
    });
    if (mine.length === 0) return;
    setValues((prev) => {
      const next = new Map(prev);
      for (const { row, key } of mine) {
        // A text stands for a missing value: no number to work with.
        if (row.text) next.delete(key);
        else next.set(key, inVolts(row.value, row.unit));
      }
      return next;
    });
    setCells((prev) => {
      const next = new Map(prev);
      for (const { row } of mine) next.set(row.pid, row.text ? row.text : quantity(row.value, row.unit, 2, row.name));
      return next;
    });
    setRefreshed(true);
  });

  useBackendEvent("custom_read", ({ ok, failed, firstError }) => {
    if (ok === 0 && failed > 0) {
      setStatus(tr("Keine Antwort vom Batteriesteuergerät: %1. Passt das Paket zum Auto, und ist die Zündung an?", withoutStop(firstError)));
    } else if (failed > 0) {
      setStatus(tr("%1 Werte gelesen, %2 ohne Antwort.", ok, failed));
    } else {
      setStatus(tr.n("%n Wert(e) gelesen.", ok));
    }
  });

  // Health, power, cell spread, charge and temperature come worked out from
  // the backend (val{BatteryHealth} and the others).
  const v = values;
  const has = (key: string) => v.has(key);
  const get = (key: string) => v.get(key) ?? 0;

  const soh = battery.get(BATTERY_HEALTH_KEY);
  let ring = { score: -1, caption: tr("Akkugesundheit"), sub: refreshed ? tr("noch nicht gelesen") : tr("SOH") };
  if (soh !== undefined) {
    ring = {
      score: Math.min(100, Math.max(0, Math.round(soh))),
      caption: soh >= 90 ? tr("Wie neu") : soh >= 80 ? tr("Gut") : soh >= 70 ? tr("Gebraucht") : tr("Deutlich gealtert"),
      sub: tr("Akkugesundheit"),
    };
  }
  const soc = battery.get(BATTERY_CHARGE_KEY);
  const charge = soc !== undefined ? `${num(soc, 0)} %` : "--";
  const chargeNote =
    has("SOC BMS") && has("SOC display") ? tr("Anzeige %1 %, Batteriesteuergerät intern %2 %", num(get("SOC display"), 1), num(get("SOC BMS"), 1)) : "";

  const cellsKnown = has("Cell V max") && has("Cell V min");
  const spread = battery.get(BATTERY_CELL_SPREAD_KEY);
  const spreadMv = (spread ?? 0) * 1000;
  // A healthy pack keeps its cells within a few hundredths of a volt.
  const spreadTone = spreadMv < 30 ? "var(--good)" : spreadMv < 80 ? "var(--warn)" : "var(--bad)";
  const temp = battery.get(BATTERY_TEMPERATURE_KEY) ?? null;

  // One plain sentence on what the numbers mean.
  const advice: string[] = [];
  if (soh !== undefined && soh < 70) {
    advice.push(
      tr(
        "Der Akku hat deutlich an Kapazität verloren. Reichweite und Ladeleistung sind spürbar geringer; Garantiebedingungen prüfen, viele Hersteller garantieren 70 %.",
      ),
    );
  }
  if (spreadMv > 80) {
    advice.push(
      tr(
        "Die Zellen sind ungleich geladen. Einmal langsam auf 100 % laden und einige Stunden stehen lassen hilft dem Ausgleich; bleibt es so, in die Werkstatt.",
      ),
    );
  }
  const shown = refreshed;
  // Nothing read yet, or no answer: one card says so instead of a page of
  // empty tiles.
  const empty = cells.size === 0;

  const header = (
    <PageHeader
      eyebrow={tr("Messen")}
      title={tr("Akku von E-Auto und Hybrid")}
      subtitle={tr(
        "Akkugesundheit, Ladestand, Zellen und Temperaturen direkt aus dem Batteriesteuergerät. Die Werte kommen aus belegten Herstellerlisten, die Quelle steht bei jedem Wert.",
      )}
    />
  );
  if (overKkl) {
    return (
      <Page className="ev-page">
        {header}
        <KklCannot text={kkl("Akkudaten von E-Autos und Hybriden gibt es nur über einen OBD-Adapter, nicht über das KKL-Kabel.")} />
      </Page>
    );
  }

  return (
    <Page className="ev-page">
      {header}

      <div className="ev-bar">
        <Select<string>
          className="ev-pack"
          aria-label={t("caruspex::UsedCarPage", "Akku")}
          value={packId}
          options={packs.map((p) => ({ value: p.id, label: p.title }))}
          onChange={(id: string) => {
            byHand.current = { car, pack: id };
            choosePack(id);
          }}
        />
        <Button variant="primary" icon="battery" disabled={!connected} onClick={readNow}>
          {tr("Akku lesen")}
        </Button>
        <Button icon={running ? "pause" : "play"} disabled={!connected} onClick={toggleLive}>
          {running ? tr("Anhalten") : tr("Laufend lesen")}
        </Button>
      </div>
      {pack?.listen && pack.description ? <div className="hint ev-status">{pack.description}</div> : null}
      {empty ? null : <div className="hint ev-status">{status}</div>}

      {empty ? (
        <EmptyState card icon="battery" title={t("caruspex::StatsPage", "Noch keine Messwerte")} text={status}>
          {connected ? null : (
            <Button variant="primary" icon="plug" onClick={() => navigate("connect")}>
              {t("caruspex::MainWindow", "Verbinden")}
            </Button>
          )}
        </EmptyState>
      ) : (
        <>
          <Card className="ev-hero">
            <div className="ev-hero-row">
              <ScoreRing size={220} score={ring.score} caption={ring.caption} subcaption={ring.sub} />
              <div className="ev-charge">
                <div className="eyebrow">{tr("Ladestand")}</div>
                <div className="ev-charge-value num ltr"><Value text={charge} /></div>
                {chargeNote ? <div className="subtle">{chargeNote}</div> : null}
                {advice.length > 0 ? <div className="ev-advice wrap">{advice.join("\n")}</div> : null}
              </div>
            </div>
          </Card>

          <div className="ev-tiles">
            <StatTile icon="zap" caption={tr("Spannung")} value={shown ? (has("Batt V") ? num(get("Batt V"), 1) : "--") : undefined} unit={shown ? "V" : undefined} />
            <StatTile icon="activity" caption={tr("Strom")} value={shown ? (has("Batt A") ? num(get("Batt A"), 1) : "--") : undefined} unit={shown ? "A" : undefined} />
            <StatTile icon="bolt-circle" caption={tr("Leistung")} value={shown ? (battery.has(BATTERY_POWER_KEY) ? num(battery.get(BATTERY_POWER_KEY)!, 1) : "--") : undefined} unit={shown ? "kW" : undefined} />
            <StatTile
              icon="battery"
              caption={tr("Zellen")}
              value={cellsKnown ? `${num(get("Cell V min"), 2)} / ${num(get("Cell V max"), 2)}` : undefined}
              unit={cellsKnown ? "V" : undefined}
            />
            <StatTile
              icon="sliders"
              caption={tr("Zellspreizung")}
              value={spread !== undefined ? num(spreadMv, 0) : undefined}
              unit={spread !== undefined ? "mV" : undefined}
              state={spread !== undefined ? spreadTone : undefined}
              note={spread !== undefined ? (spreadMv < 30 ? tr("gleichmäßig") : spreadMv < 80 ? tr("etwas ungleich") : tr("deutlich ungleich")) : undefined}
            />
            <StatTile
              icon="thermometer"
              caption={tr("Akkutemperatur")}
              value={temp !== null ? num(toShown(temp, "°C"), 0) : undefined}
              unit={temp !== null ? shownUnit("°C") : undefined}
              state={temp !== null ? (temp > 45 ? "var(--bad)" : temp < 0 ? "var(--info)" : "var(--good)") : undefined}
              note={temp !== null && has("Batt T min") ? tr("kälteste Stelle %1", quantity(get("Batt T min"), "°C")) : undefined}
            />
            <StatTile
              icon="battery"
              caption={tr("12-Volt-Batterie")}
              value={has("12V") ? num(get("12V"), 1) : undefined}
              unit={has("12V") ? "V" : undefined}
              state={has("12V") ? (get("12V") < 12 ? "var(--warn)" : "var(--good)") : undefined}
            />
          </div>
        </>
      )}

      <Card title={tr("Alle Werte")}>
        {pack?.unconfirmed ? <div className="hint wrap">{pack.unconfirmed}</div> : null}
        {alarmKeys.length > 0 ? (
          <div className="ev-alarm">
            <div className="hint wrap">
              {tr("%1 Werte mit Warndreieck bleiben beim Lesen außen vor: Ihr Steuergerät kann bei manchen Autos dieser Marke die Alarmanlage auslösen.", alarmKeys.length)}
            </div>
            <Button small disabled={!connected} onClick={() => void call("read_custom", { keys: alarmKeys })}>
              {tr("Trotzdem lesen")}
            </Button>
          </div>
        ) : null}
        <div className="table-wrap ev-table">
          <table className="table">
            <thead>
              <tr>
                <th>{tr("Wert")}</th>
                <th>{tr("Messung")}</th>
                <th>{tr("Quelle")}</th>
              </tr>
            </thead>
            <tbody>
              {(pack?.values ?? []).map((row) => (
                <tr key={row.key}>
                  <td>
                    {row.alarm ? <Icon name="alert" size={14} className="ev-alarm-icon" /> : null}
                    {row.name}
                  </td>
                  <td className="num ev-cell">
                    <span className="ltr">{cells.get(row.key) ?? "--"}</span>
                  </td>
                  <td className="faint ev-source">{row.source}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Card>
    </Page>
  );
}
