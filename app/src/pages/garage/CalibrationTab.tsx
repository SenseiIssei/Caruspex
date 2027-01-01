// Garage Calibration tab: per-car, per-curve configuration, opt-in driving
// collection, guided measured steps, reference points, and observation list.
import { useCallback, useEffect, useMemo, useState } from "react";
import {
  call,
  type CalibrationCurveConfig,
  type CalibrationCurveList,
  type CalibrationLiveStatus,
  type CalibrationObservation,
  type GarageCar,
} from "../../api";
import { confirm } from "../../components/Modal";
import { toast } from "../../components/Toast";
import { Button, Card, Check, EmptyState, Note, NumberInput, Pill, Select, StatusLine, TextInput } from "../../components/ui";
import { translator } from "../../i18n";
import { fromShown, shownUnit, toShown, useUnits } from "../../lib/units";
import { carValue } from "../../state/carAccess";
import { carKey, isoDate, setFuelGaugeStopsAt, setFuelReliableFrom } from "../../state/garage";
import { engineOfCar } from "../../state/tripSetup";
import { useSession } from "../../state/session";
import {
  buildPresetCurve,
  formatBytes,
  formatNum,
  groupObservations,
  isBatteryCurve,
  MAF_GS_TO_LITRES_PER_SEC,
  PER_HOUR_TO_PER_SEC,
  type CalibrationPresetId,
} from "./calibrationPresets";
import { cancelText } from "./shared";

const tr = translator("caruspex::CalibrationTab");

/** A curve of the fuel level of the tank: the fuel preset names it fuel_level. */
export function isFuelCurve(cfg: CalibrationCurveConfig): boolean {
  return cfg.name.trim() === "fuel_level";
}

/** A typed sender point: undefined for an empty field, null for no number. */
function parsePoint(text: string): number | undefined | null {
  const trimmed = text.trim();
  if (trimmed === "") return undefined;
  if (!/^[-+]?(\d+([.,]\d*)?|[.,]\d+)$/.test(trimmed)) return null;
  const value = Number(trimmed.replace(",", "."));
  return Number.isFinite(value) ? value : null;
}

const LIVE_POLL_MS = 1000;

export function CalibrationTab({ car }: { car: GarageCar }) {
  const id = carKey(car);
  useUnits();
  const connected = useSession((s) => s.connected);
  const sessionCarId = useSession((s) => s.carId || s.vin);
  const routeKind = useSession((s) => s.route?.kind ?? "");
  const isCurrent = connected && !!sessionCarId && sessionCarId === id;
  const isSimulated = routeKind === "demo" || routeKind === "replay";

  const [list, setList] = useState<CalibrationCurveList | null>(null);
  const [selectedName, setSelectedName] = useState("");
  const [draft, setDraft] = useState<CalibrationCurveConfig | null>(null);
  const [creating, setCreating] = useState(false);
  const [preset, setPreset] = useState<CalibrationPresetId>("fuel");
  // The fuel sender points of the car, as typed in the curve setup.
  const [reliableFrom, setReliableFrom] = useState("");
  const [stopsAt, setStopsAt] = useState("");
  useEffect(() => {
    const from = carValue("FuelReliableFrom", car);
    const stops = carValue("FuelGaugeStopsAt", car);
    setReliableFrom(from === undefined ? "" : String(from));
    setStopsAt(stops === undefined ? "" : String(stops));
  }, [car]);

  const [observations, setObservations] = useState<CalibrationObservation[]>([]);
  const [obsWarnings, setObsWarnings] = useState<string[]>([]);
  const [live, setLive] = useState<CalibrationLiveStatus | null>(null);

  const [stepAmount, setStepAmount] = useState<number>(0);
  const [anchorValue, setAnchorValue] = useState<number>(0);
  const [includeRawExport, setIncludeRawExport] = useState(false);
  const [saving, setSaving] = useState(false);

  const refreshCurves = useCallback(async () => {
    try {
      const res = await call("calibration_list_curves", { carId: id });
      setList(res);
      setSelectedName((prev) => {
        if (prev && res.curves.some((c) => c.config.name === prev)) return prev;
        return res.curves[0]?.config.name ?? "";
      });
    } catch (error) {
      toast(tr("Kalibrierdaten konnten nicht geladen werden: %1", String(error)), "error");
    }
  }, [id]);

  const refreshObservations = useCallback(
    async (curveName: string) => {
      if (!curveName) {
        setObservations([]);
        setObsWarnings([]);
        return;
      }
      try {
        const res = await call("calibration_list_observations", { carId: id, curveName });
        setObservations(res.observations);
        setObsWarnings(res.warnings);
      } catch (error) {
        toast(tr("Messdaten konnten nicht geladen werden: %1", String(error)), "error");
      }
    },
    [id],
  );

  useEffect(() => {
    void refreshCurves();
  }, [refreshCurves]);

  const activeSummary = useMemo(
    () => list?.curves.find((c) => c.config.name === selectedName) ?? null,
    [list, selectedName],
  );

  useEffect(() => {
    if (!creating) {
      setDraft(activeSummary ? structuredClone(activeSummary.config) : null);
    }
    void refreshObservations(selectedName);
  }, [activeSummary, creating, refreshObservations, selectedName]);

  useEffect(() => {
    if (!selectedName || creating) {
      setLive(null);
      return;
    }
    let stopped = false;
    const poll = async () => {
      try {
        const st = await call("calibration_live_status", { carId: id, curveName: selectedName });
        if (!stopped) setLive(st);
      } catch {
        // Live status polling is best-effort while the tab is open.
      }
    };
    void poll();
    const timer = setInterval(() => void poll(), LIVE_POLL_MS);
    return () => {
      stopped = true;
      clearInterval(timer);
    };
  }, [id, selectedName, creating]);

  const startAddCurve = (which: CalibrationPresetId) => {
    setPreset(which);
    setCreating(true);
    setDraft(buildPresetCurve(which, car));
  };

  const saveDraft = async () => {
    if (!draft) return;
    // Saving under a name that is taken would replace that curve.
    if (creating && list?.curves.some((c) => c.config.name === draft.name.trim())) {
      toast(tr("Es gibt schon eine Kurve mit dem Namen %1.", draft.name.trim()), "error");
      return;
    }
    // The air mass of a diesel says nothing about its fuel.
    if (
      draft.rate &&
      !draft.rate.sensor.pack &&
      draft.rate.sensor.request.trim().toUpperCase() === "0110" &&
      engineOfCar(car).fuel === 2
    ) {
      toast(tr("Beim Diesel lässt sich der Verbrauch nicht aus der Luftmasse berechnen. Nimm 015E als Fluss-Sensor."), "error");
      return;
    }
    const points = isFuelCurve(draft) ? [parsePoint(reliableFrom), parsePoint(stopsAt)] : undefined;
    if (points && points.some((v) => v === null)) {
      toast(tr("Bitte eine Zahl eingeben oder das Feld leer lassen."), "error");
      return;
    }
    setSaving(true);
    try {
      const saved = await call("calibration_save_curve", { carId: id, config: draft });
      if (points) {
        setFuelReliableFrom(id, points[0] ?? undefined);
        setFuelGaugeStopsAt(id, points[1] ?? undefined);
      }
      setCreating(false);
      setSelectedName(saved.name);
      await refreshCurves();
      toast(tr("Kurve gespeichert: %1", saved.name), "success");
    } catch (error) {
      toast(String(error), "error");
    } finally {
      setSaving(false);
    }
  };

  const deleteSelectedCurve = async () => {
    if (!activeSummary) return;
    const name = activeSummary.config.name;
    const ok = await confirm({
      title: tr("Kurve löschen"),
      text: tr(
        "Die Kalibrierdaten der Kurve \"%1\" löschen? Die Tabelle in der Garage bleibt unverändert.",
        name,
      ),
      confirm: tr("Löschen"),
      cancel: cancelText(),
      danger: true,
    });
    if (!ok) return;
    try {
      await call("calibration_delete_curve", { carId: id, curveName: name });
      setSelectedName("");
      await refreshCurves();
      toast(tr("Kurve gelöscht: %1", name), "success");
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const toggleSwitches = async (collect: boolean, rawCapture: boolean) => {
    if (!activeSummary) return;
    try {
      await call("calibration_set_switches", {
        carId: id,
        curveName: activeSummary.config.name,
        collect,
        rawCapture: collect && rawCapture,
      });
      await refreshCurves();
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const isVolumeCurve =
    activeSummary?.config.capacity?.unit.toLowerCase() === "l" ||
    activeSummary?.config.rate?.integratedUnit.toLowerCase() === "l";
  const stepUnitLabel = isVolumeCurve
    ? shownUnit("l")
    : activeSummary?.config.capacity?.unit ||
      activeSummary?.config.rate?.integratedUnit ||
      activeSummary?.config.outputUnit ||
      "";

  const startSteps = async () => {
    if (!activeSummary) return;
    try {
      await call("calibration_step_start", { carId: id, curveName: activeSummary.config.name });
      const st = await call("calibration_live_status", { carId: id, curveName: activeSummary.config.name });
      setLive(st);
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const captureStepStart = async () => {
    if (!activeSummary) return;
    try {
      await call("calibration_step_capture_start", { carId: id, curveName: activeSummary.config.name });
      const st = await call("calibration_live_status", { carId: id, curveName: activeSummary.config.name });
      setLive(st);
      toast(tr("Startwert übernommen"), "success");
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const recordStep = async () => {
    if (!activeSummary) return;
    const delta = isVolumeCurve ? fromShown(stepAmount, "l") : stepAmount;
    const unit = isVolumeCurve ? "L" : stepUnitLabel;
    try {
      await call("calibration_step_record", {
        carId: id,
        curveName: activeSummary.config.name,
        deltaObs: delta,
        deltaUnit: unit,
      });
      setStepAmount(0);
      await refreshObservations(activeSummary.config.name);
      await refreshCurves();
      toast(tr("Schritt gespeichert"), "success");
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const finishSteps = async () => {
    try {
      await call("calibration_step_finish");
      if (activeSummary) {
        const st = await call("calibration_live_status", { carId: id, curveName: activeSummary.config.name });
        setLive(st);
      }
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const recordAnchor = async () => {
    if (!activeSummary) return;
    try {
      await call("calibration_record_anchor", {
        carId: id,
        curveName: activeSummary.config.name,
        yObs: anchorValue,
      });
      await refreshObservations(activeSummary.config.name);
      await refreshCurves();
      toast(tr("Referenzpunkt gespeichert"), "success");
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const toggleExclude = async (obs: CalibrationObservation) => {
    if (!activeSummary) return;
    try {
      await call("calibration_set_observation_excluded", {
        carId: id,
        curveName: activeSummary.config.name,
        id: obs.id,
        excluded: !obs.excluded,
      });
      await refreshObservations(activeSummary.config.name);
      await refreshCurves();
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const removeObservation = async (obs: CalibrationObservation) => {
    if (!activeSummary) return;
    try {
      await call("calibration_delete_observation", {
        carId: id,
        curveName: activeSummary.config.name,
        id: obs.id,
      });
      await refreshObservations(activeSummary.config.name);
      await refreshCurves();
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const clearCurveObservations = async (name: string) => {
    const ok = await confirm({
      title: tr("Gesammelte Daten löschen"),
      text: tr(
        "Alle gesammelten Messdaten der Kurve \"%1\" löschen? Die Einstellungen der Kurve bleiben erhalten.",
        name,
      ),
      confirm: tr("Löschen"),
      cancel: cancelText(),
      danger: true,
    });
    if (!ok) return;
    try {
      await call("calibration_clear_observations", { carId: id, curveName: name });
      if (name === selectedName) await refreshObservations(selectedName);
      await refreshCurves();
      toast(tr("Messdaten gelöscht"), "success");
    } catch (error) {
      toast(String(error), "error");
    }
  };

  const clearAllObservations = async () => {
    if (!activeSummary) return;
    await clearCurveObservations(activeSummary.config.name);
  };

  const exportData = async (format: "json" | "jsonl") => {
    if (!activeSummary) return;
    try {
      const content = await call("calibration_export", {
        carId: id,
        curveName: activeSummary.config.name,
        format,
        includeRaw: format === "json" && includeRawExport,
      });
      const ext = format === "jsonl" ? "jsonl" : "json";
      const path = await call("save_text_file", {
        title: tr("Kalibrierdaten exportieren"),
        suggestedName: `caruspex-calibration-${activeSummary.config.name}-${isoDate()}.${ext}`,
        filters: [{ name: `*.${ext}`, extensions: [ext] }],
        content,
      });
      if (path) toast(tr("Export gespeichert: %1", path), "success");
    } catch (error) {
      toast(tr("Export fehlgeschlagen: %1", String(error)), "error");
    }
  };

  const grouped = useMemo(() => groupObservations(observations), [observations]);
  const allWarnings = [...(list?.warnings ?? []), ...(activeSummary?.warnings ?? []), ...obsWarnings];

  const collectingStatus = () => {
    if (!activeSummary) return { text: tr("Keine Kurve gewählt"), tone: "var(--muted)" };
    if (list?.storeFull) return { text: tr("Speicherlimit erreicht, Sammlung pausiert"), tone: "var(--warn)" };
    if (isSimulated) return { text: tr("Demo oder Wiedergabe: es wird nichts gesammelt"), tone: "var(--muted)" };
    if (!activeSummary.config.collect) return { text: tr("Sammlung beim Fahren ist aus"), tone: "var(--muted)" };
    if (live?.collecting) return { text: tr("Sammelt Daten dieser Fahrt"), tone: "var(--ok)" };
    return { text: tr("Wartet auf das verbundene Fahrzeug"), tone: "var(--accent)" };
  };
  const status = collectingStatus();

  return (
    <div className="garage-tab">
      <div className="small subtle">
        {tr(
          "Zeigt der Tank oder ein anderer Fühler ungenau an, lässt sich das mit einer Kurve ausgleichen. Hier sammelt Caruspex die Messwerte dafür. Stimmen die Anzeigen, brauchst du das nicht.",
        )}
      </div>
      {allWarnings.length > 0 ? (
        <Note icon="alert" tone="var(--warn)" title={tr("Beschädigte Kalibrierdaten übersprungen")}>
          {allWarnings.map((w, i) => (
            <div key={i} className="small">
              {w}
            </div>
          ))}
        </Note>
      ) : null}

      {/* 1. Curves card */}
      <Card title={tr("Kurven")}>
        <div className="garage-bar">
          {list && list.curves.length > 0 ? (
            <Select
              aria-label={tr("Kurve wählen")}
              value={selectedName}
              onChange={(v) => {
                setCreating(false);
                setSelectedName(v);
              }}
              options={list.curves.map((c) => ({
                value: c.config.name,
                label: `${c.config.name} (${c.config.x.name || c.config.x.request}, ${c.observationCount})`,
              }))}
            />
          ) : (
            <span className="subtle">{tr("Für dieses Fahrzeug ist noch keine Kurve angelegt.")}</span>
          )}
          <Select<CalibrationPresetId>
            aria-label={tr("Vorlage für neue Kurve")}
            value={preset}
            onChange={setPreset}
            options={[
              { value: "fuel", label: tr("Vorlage: Tankstand") },
              { value: "battery", label: tr("Vorlage: Batterieladung") },
              { value: "temp_pressure", label: tr("Vorlage: Temperatur oder Druck") },
              { value: "custom", label: tr("Vorlage: Eigener Sensor") },
            ]}
          />
          <Button variant="primary" icon="chart" onClick={() => startAddCurve(preset)}>
            {tr("Kurve hinzufügen")}
          </Button>
          {activeSummary && !creating ? (
            <Button variant="ghost" icon="trash" onClick={() => void deleteSelectedCurve()}>
              {tr("Kurve löschen")}
            </Button>
          ) : null}
        </div>
      </Card>

      {/* 2. Curve settings card */}
      {draft ? (
        <Card title={creating ? tr("Neue Kurve einrichten") : tr("Einstellungen der Kurve")}>
          <div className="form-grid garage-form">
            <label htmlFor="cal-name">{tr("Name der Kurve (INTERP)")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-name"
                value={draft.name}
                disabled={!creating}
                placeholder="fuel_level"
                onChange={(v) => setDraft({ ...draft, name: v })}
              />
            </div>

            <label htmlFor="cal-x-req">{tr("Sensor (x-Achse) Anfrage")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-x-req"
                value={draft.x.request}
                placeholder="012F"
                onChange={(v) => setDraft({ ...draft, x: { ...draft.x, request: v } })}
              />
            </div>

            <label htmlFor="cal-x-pack">{tr("Sensor (x-Achse) Paket")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-x-pack"
                value={draft.x.pack}
                placeholder={tr("leer für Standard-OBD-II")}
                onChange={(v) => setDraft({ ...draft, x: { ...draft.x, pack: v } })}
              />
            </div>

            <label htmlFor="cal-x-header">{tr("Sensor (x-Achse) Header")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-x-header"
                value={draft.x.header ?? ""}
                placeholder="C410F1"
                onChange={(v) => setDraft({ ...draft, x: { ...draft.x, header: v } })}
              />
            </div>

            <label htmlFor="cal-x-name">{tr("Sensor (x-Achse) Name")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-x-name"
                value={draft.x.name}
                placeholder={tr("z.B. Tankstand")}
                onChange={(v) => setDraft({ ...draft, x: { ...draft.x, name: v } })}
              />
            </div>

            <label htmlFor="cal-x-unit">{tr("Einheit des Sensors")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-x-unit"
                value={draft.x.unit ?? ""}
                placeholder="%"
                onChange={(v) => setDraft({ ...draft, x: { ...draft.x, unit: v } })}
              />
            </div>

            <label htmlFor="cal-out-unit">{tr("Ausgabe-Einheit")}</label>
            <div className="garage-form-control">
              <TextInput
                id="cal-out-unit"
                value={draft.outputUnit}
                placeholder="%"
                onChange={(v) => setDraft({ ...draft, outputUnit: v })}
              />
            </div>

            <label htmlFor="cal-mono">{tr("Verlauf")}</label>
            <div className="garage-form-control">
              <Select
                aria-label={tr("Verlauf")}
                value={draft.monotonic}
                onChange={(v) => setDraft({ ...draft, monotonic: v })}
                options={[
                  { value: "increasing", label: tr("Steigend") },
                  { value: "decreasing", label: tr("Fallend") },
                  { value: "none", label: tr("Beliebig") },
                ]}
              />
            </div>

            {isFuelCurve(draft) ? (
              <>
                <label>{tr("Wo der Tankgeber nicht mehr richtig misst (optional)")}</label>
                <p className="hint">
                  {tr("In dem Wert, den der Tankgeber vor der Kurve meldet. Gespeichert beim Fahrzeug, damit eine neue Kurve daran nichts ändert.")}
                </p>
                <div className="garage-bar">
                  <TextInput
                    aria-label={tr("Zuverlässig ab")}
                    value={reliableFrom ?? ""}
                    onChange={(v) => setReliableFrom(v)}
                  />
                  <TextInput
                    aria-label={tr("Die Anzeige bleibt stehen bei")}
                    value={stopsAt ?? ""}
                    onChange={(v) => setStopsAt(v)}
                  />
                </div>
              </>
            ) : null}

            <label>{tr("Durchfluss oder Strom, über die Zeit aufsummiert (optional)")}</label>
            <div className="garage-bar">
              <Check
                checked={!!draft.rate}
                onChange={(on) =>
                  setDraft({
                    ...draft,
                    rate: on
                      ? {
                          sensor: { pack: "", request: "015E", header: "", name: "Engine Fuel Rate", unit: "L/h" },
                          integratedUnit: "L",
                          direction: -1,
                          perSecondFactor: PER_HOUR_TO_PER_SEC,
                        }
                      : null,
                  })
                }
              >
                {tr("Fluss-Sensor nutzen")}
              </Check>
              {draft.rate ? (
                <>
                  <TextInput
                    aria-label={tr("Fluss-Anfrage")}
                    value={draft.rate.sensor.request}
                    placeholder="015E / 0110"
                    onChange={(v) => {
                      const req = v.trim().toUpperCase();
                      const factor = req === "0110" ? MAF_GS_TO_LITRES_PER_SEC : PER_HOUR_TO_PER_SEC;
                      setDraft({
                        ...draft,
                        rate: { ...draft.rate!, sensor: { ...draft.rate!.sensor, request: v }, perSecondFactor: factor },
                      });
                    }}
                  />
                  <TextInput
                    aria-label={tr("Fluss-Paket")}
                    value={draft.rate.sensor.pack}
                    placeholder={tr("leer für Standard-OBD-II")}
                    onChange={(v) =>
                      setDraft({ ...draft, rate: { ...draft.rate!, sensor: { ...draft.rate!.sensor, pack: v } } })
                    }
                  />
                  <TextInput
                    aria-label={tr("Fluss-Header")}
                    value={draft.rate.sensor.header ?? ""}
                    placeholder={tr("Header")}
                    onChange={(v) =>
                      setDraft({ ...draft, rate: { ...draft.rate!, sensor: { ...draft.rate!.sensor, header: v } } })
                    }
                  />
                  <TextInput
                    aria-label={tr("Fluss-Sensor Name")}
                    value={draft.rate.sensor.name}
                    placeholder={tr("z.B. Kraftstoffrate")}
                    onChange={(v) =>
                      setDraft({ ...draft, rate: { ...draft.rate!, sensor: { ...draft.rate!.sensor, name: v } } })
                    }
                  />
                  <TextInput
                    aria-label={tr("Einheit der Summe")}
                    value={draft.rate.integratedUnit}
                    placeholder="L / Ah"
                    onChange={(v) => setDraft({ ...draft, rate: { ...draft.rate!, integratedUnit: v } })}
                  />
                  <Select
                    aria-label={tr("Richtung")}
                    value={draft.rate.direction >= 0 ? "1" : "-1"}
                    onChange={(v) => setDraft({ ...draft, rate: { ...draft.rate!, direction: Number(v) } })}
                    options={[
                      { value: "-1", label: tr("Verbrauch (-)") },
                      { value: "1", label: tr("Zuwachs (+)") },
                    ]}
                  />
                </>
              ) : null}
            </div>

            <label>{tr("Kapazität / Maßstab (optional)")}</label>
            <div className="garage-bar">
              <Check
                checked={!!draft.capacity}
                onChange={(on) =>
                  setDraft({
                    ...draft,
                    capacity: on ? { source: "tankLitres", value: carValue("TankCapacity", car) ?? null, unit: "L", fixed: false } : null,
                  })
                }
              >
                {tr("Kapazität angeben")}
              </Check>
              {draft.capacity ? (
                <>
                  <Select
                    aria-label={tr("Quelle")}
                    value={draft.capacity.source}
                    onChange={(v) => setDraft({ ...draft, capacity: { ...draft.capacity!, source: v } })}
                    options={[
                      { value: "tankLitres", label: tr("Tankgröße des Fahrzeugs") },
                      { value: "custom", label: tr("Eigener Wert") },
                    ]}
                  />
                  {draft.capacity.source === "custom" ? (
                    <NumberInput
                      label={tr("Kapazität")}
                      value={draft.capacity.value ?? 0}
                      min={0}
                      onChange={(v) => setDraft({ ...draft, capacity: { ...draft.capacity!, value: v } })}
                    />
                  ) : null}
                  <Check
                    checked={draft.capacity.fixed}
                    onChange={(v) => setDraft({ ...draft, capacity: { ...draft.capacity!, fixed: v } })}
                  >
                    {tr("Fest (nicht schätzen)")}
                  </Check>
                </>
              ) : null}
            </div>

            <label>{tr("Aufzeichnungsarten")}</label>
            <div className="garage-bar">
              <Check
                checked={draft.collectors.integratedRate}
                onChange={(v) => setDraft({ ...draft, collectors: { ...draft.collectors, integratedRate: v } })}
              >
                {tr("Beim Fahren")}
              </Check>
              <Check
                checked={draft.collectors.measuredSteps}
                onChange={(v) => setDraft({ ...draft, collectors: { ...draft.collectors, measuredSteps: v } })}
              >
                {tr("Gemessene Schritte")}
              </Check>
              <Check
                checked={draft.collectors.referencePoints}
                onChange={(v) => setDraft({ ...draft, collectors: { ...draft.collectors, referencePoints: v } })}
              >
                {tr("Referenzpunkte")}
              </Check>
            </div>
          </div>

          <div className="garage-bar garage-actions">
            <Button variant="primary" disabled={saving} onClick={() => void saveDraft()}>
              {creating ? tr("Kurve anlegen") : tr("Einstellungen speichern")}
            </Button>
            {creating ? (
              <Button
                variant="ghost"
                onClick={() => {
                  setCreating(false);
                  setDraft(activeSummary ? structuredClone(activeSummary.config) : null);
                }}
              >
                {cancelText()}
              </Button>
            ) : null}
          </div>
        </Card>
      ) : null}

      {/* 3. Collecting card */}
      {activeSummary && !creating ? (
        <Card title={tr("Datensammlung")}>
          <div className="garage-tab">
            <Check
              checked={activeSummary.config.collect}
              onChange={(on) => void toggleSwitches(on, activeSummary.config.rawCapture)}
            >
              {tr("Kalibrierdaten beim Fahren sammeln")}
            </Check>
            <Check
              checked={activeSummary.config.rawCapture}
              disabled={!activeSummary.config.collect}
              onChange={(on) => void toggleSwitches(activeSummary.config.collect, on)}
            >
              {tr("Zusätzlich die Rohwerte jeder Fahrt behalten")}
            </Check>
            <StatusLine text={status.text} tone={status.tone} />
            <div className="row wrap-row small subtle">
              <span>{tr("Fahrten: %1", String(activeSummary.driveCount))}</span>
              <span>
                {tr("Messungen: %1 (%2 aktiv)", String(activeSummary.observationCount), String(activeSummary.activeCount))}
              </span>
              <span>
                {tr(
                  "Speicher: %1 / %2",
                  formatBytes(list?.carBytesUsed ?? activeSummary.bytesUsed),
                  formatBytes(list?.storeLimitBytes ?? 8 * 1024 * 1024),
                )}
              </span>
            </div>
            {list?.storeFull ? (
              <Note icon="alert" tone="var(--warn)" title={tr("Speicher für Kalibrierdaten ist voll")}>
                <div className="small">
                  {tr(
                    "Die Sammlung ist pausiert. Lösche die Messdaten einer Kurve, damit wieder gesammelt werden kann. Exportiere sie vorher, wenn du sie behalten willst.",
                  )}
                </div>
                <div className="garage-rows">
                  {list.curves.map((c) => (
                    <div key={c.config.name} className="garage-line small">
                      <span className="grow">
                        {c.config.name}: {formatBytes(c.bytesUsed)}, {tr("Messungen: %1", String(c.observationCount))}
                      </span>
                      <Button
                        small
                        variant="ghost"
                        icon="trash"
                        onClick={() => void clearCurveObservations(c.config.name)}
                      >
                        {tr("Daten dieser Kurve löschen")}
                      </Button>
                    </div>
                  ))}
                </div>
              </Note>
            ) : null}
          </div>
        </Card>
      ) : null}

      {/* 4. Record card */}
      {activeSummary && !creating ? (
        <Card title={tr("Aufzeichnen")}>
          {!isCurrent ? (
            <Note icon="plug" tone="var(--muted)">
              {tr("Zum Aufzeichnen von Schritten oder Referenzpunkten muss dieses Fahrzeug verbunden sein.")}
            </Note>
          ) : isSimulated ? (
            <Note icon="alert" tone="var(--muted)">
              {tr("Demo- und Wiedergabe-Verbindungen schreiben keine Kalibrierdaten.")}
            </Note>
          ) : (
            <div className="garage-tab">
              {isBatteryCurve(activeSummary.config) ? (
                <Note icon="info" tone="var(--accent)">
                  {tr("Batteriespannung hängt von Last und Zellchemie ab: Referenzpunkte möglichst im Ruhezustand aufnehmen.")}
                </Note>
              ) : null}

              <div className="row wrap-row small">
                <span>
                  {tr(
                    "Aktueller Rohwert: %1 %2",
                    live?.currentX !== null && live?.currentX !== undefined ? formatNum(live.currentX, 2) : "-",
                    activeSummary.config.x.unit ?? "",
                  )}
                </span>
                {live?.steady ? (
                  <Pill tone="var(--ok)">{tr("Wert ist ruhig")}</Pill>
                ) : (
                  <Pill tone="var(--warn)">
                    {tr("Warte, bis der Wert ruhig ist (%1 s)", String(Math.ceil(live?.remainingS ?? 5)))}
                  </Pill>
                )}
              </div>

              {activeSummary.config.collectors.integratedRate ? (
                <div className="small subtle">
                  {live?.collecting
                    ? tr("Fahrt-Sammlung: aktiv (speichert am Ende der Fahrt).")
                    : tr("Fahrt-Sammlung: aus. Manuelle Modi funktionieren trotzdem.")}
                </div>
              ) : null}

              {activeSummary.config.collectors.measuredSteps ? (
                <div className="garage-tab">
                  <strong>{tr("Gemessene Schritte")}</strong>
                  <div className="small subtle">
                    {tr(
                      "Erst den Startwert übernehmen. Dann eine bekannte Menge zugeben, zum Beispiel 5 Liter tanken, und sie hier eintragen.",
                    )}
                  </div>
                  {!live?.stepSession ? (
                    <div className="garage-bar">
                      <Button variant="primary" onClick={() => void startSteps()}>
                        {tr("Schritte aufzeichnen starten")}
                      </Button>
                    </div>
                  ) : (
                    <div className="garage-tab">
                      {live.stepSession.xStart === null ? (
                        <div className="garage-bar">
                          <Button variant="primary" disabled={!live.steady} onClick={() => void captureStepStart()}>
                            {tr("Startwert übernehmen")}
                          </Button>
                          <Button variant="ghost" onClick={() => void finishSteps()}>
                            {tr("Beenden")}
                          </Button>
                        </div>
                      ) : (
                        <div className="garage-bar">
                          <span className="small">
                            {tr(
                              "Startwert: %1 %2 (Schritte: %3)",
                              formatNum(live.stepSession.xStart, 2),
                              activeSummary.config.x.unit ?? "",
                              String(live.stepSession.stepsRecorded),
                            )}
                          </span>
                          <NumberInput
                            label={tr("Zugegebene Menge")}
                            value={stepAmount}
                            onChange={setStepAmount}
                          />
                          <span className="small">{stepUnitLabel}</span>
                          <Button
                            variant="primary"
                            disabled={!live.steady || stepAmount === 0}
                            onClick={() => void recordStep()}
                          >
                            {tr("Nächster Schritt")}
                          </Button>
                          <Button variant="ghost" onClick={() => void finishSteps()}>
                            {tr("Beenden")}
                          </Button>
                        </div>
                      )}
                    </div>
                  )}
                </div>
              ) : null}

              {activeSummary.config.collectors.referencePoints ? (
                <div className="garage-tab">
                  <strong>{tr("Referenzpunkt")}</strong>
                  <div className="small subtle">
                    {tr(
                      "Kennst du den wahren Wert, zum Beispiel bei vollem Tank, trag ihn hier ein. Caruspex merkt sich dazu, was der Sensor gerade misst.",
                    )}
                  </div>
                  <div className="garage-bar">
                    <NumberInput
                      label={tr("Bekannter wahrer Wert")}
                      value={anchorValue}
                      onChange={setAnchorValue}
                    />
                    <span className="small">{activeSummary.config.outputUnit}</span>
                    <Button variant="primary" disabled={!live?.steady} onClick={() => void recordAnchor()}>
                      {tr("Punkt speichern")}
                    </Button>
                  </div>
                </div>
              ) : null}
            </div>
          )}
        </Card>
      ) : null}

      {/* 5. Collected data card */}
      {activeSummary && !creating ? (
        <Card title={tr("Gesammelte Daten")}>
          {observations.length === 0 ? (
            <EmptyState icon="file" title={tr("Noch keine Messdaten gesammelt")}>
              <div className="subtle small">
                {tr("Schalte oben die Datensammlung beim Fahren ein oder zeichne Schritte oder Referenzpunkte auf.")}
              </div>
            </EmptyState>
          ) : (
            <div className="garage-tab">
              {grouped.driving.length > 0 ? (
                <div className="garage-rows">
                  <strong className="small">{tr("Fahrten (%1)", String(grouped.driving.length))}</strong>
                  {grouped.driving.map((o) => {
                    const first = o.points[0]?.x;
                    const last = o.points[o.points.length - 1]?.x;
                    const totalInt = o.points[o.points.length - 1]?.integral ?? 0;
                    const shownInt =
                      o.integralUnit?.toLowerCase() === "l"
                        ? `${formatNum(toShown(totalInt, "l"), 2)} ${shownUnit("l")}`
                        : `${formatNum(totalInt, 2)} ${o.integralUnit ?? ""}`;
                    return (
                      <div key={o.id} className="garage-line small">
                        <span className="grow">
                          {tr("Fahrt %1", String(o.drive))}: {formatNum(first ?? NaN, 1)} -&gt; {formatNum(last ?? NaN, 1)}{" "}
                          {o.xUnit ?? ""} ({shownInt}, {o.points.length} {tr("Blöcke")})
                        </span>
                        {o.excluded ? <Pill tone="var(--muted)">{tr("Ausgeschlossen")}</Pill> : null}
                        <Button small variant="ghost" onClick={() => void toggleExclude(o)}>
                          {o.excluded ? tr("Wieder einbeziehen") : tr("Ausschließen")}
                        </Button>
                        <Button small variant="ghost" icon="trash" title={tr("Löschen")} onClick={() => void removeObservation(o)} />
                      </div>
                    );
                  })}
                </div>
              ) : null}

              {grouped.stops.length > 0 ? (
                <div className="garage-rows">
                  <strong className="small">{tr("Beruhigte Stopps (%1)", String(grouped.stops.length))}</strong>
                  {grouped.stops.map((o) => (
                    <div key={o.id} className="garage-line small">
                      <span className="grow">
                        {tr("Fahrt %1", String(o.drive))}: {formatNum(o.x, 2)} {o.xUnit ?? ""} ({o.n} {tr("Werte")},{" "}
                        {formatNum(o.durationS, 0)} s)
                      </span>
                      {o.excluded ? <Pill tone="var(--muted)">{tr("Ausgeschlossen")}</Pill> : null}
                      <Button small variant="ghost" onClick={() => void toggleExclude(o)}>
                        {o.excluded ? tr("Wieder einbeziehen") : tr("Ausschließen")}
                      </Button>
                      <Button small variant="ghost" icon="trash" title={tr("Löschen")} onClick={() => void removeObservation(o)} />
                    </div>
                  ))}
                </div>
              ) : null}

              {grouped.steps.length > 0 ? (
                <div className="garage-rows">
                  <strong className="small">{tr("Gemessene Schritte (%1)", String(grouped.steps.length))}</strong>
                  {grouped.steps.map((o) => {
                    const shownDelta =
                      o.deltaUnit?.toLowerCase() === "l"
                        ? `${formatNum(toShown(o.deltaObs, "l"), 2)} ${shownUnit("l")}`
                        : `${formatNum(o.deltaObs, 2)} ${o.deltaUnit ?? ""}`;
                    return (
                      <div key={o.id} className="garage-line small">
                        <span className="grow">
                          {formatNum(o.xStart, 2)} -&gt; {formatNum(o.xEnd, 2)} {o.xUnit ?? ""} ({shownDelta})
                        </span>
                        {o.excluded ? <Pill tone="var(--muted)">{tr("Ausgeschlossen")}</Pill> : null}
                        <Button small variant="ghost" onClick={() => void toggleExclude(o)}>
                          {o.excluded ? tr("Wieder einbeziehen") : tr("Ausschließen")}
                        </Button>
                        <Button small variant="ghost" icon="trash" title={tr("Löschen")} onClick={() => void removeObservation(o)} />
                      </div>
                    );
                  })}
                </div>
              ) : null}

              {grouped.anchors.length > 0 ? (
                <div className="garage-rows">
                  <strong className="small">{tr("Referenzpunkte (%1)", String(grouped.anchors.length))}</strong>
                  {grouped.anchors.map((o) => (
                    <div key={o.id} className="garage-line small">
                      <span className="grow">
                        {formatNum(o.x, 2)} {o.xUnit ?? ""} -&gt; {formatNum(o.yObs, 2)} {o.yUnit ?? ""}
                      </span>
                      {o.excluded ? <Pill tone="var(--muted)">{tr("Ausgeschlossen")}</Pill> : null}
                      <Button small variant="ghost" onClick={() => void toggleExclude(o)}>
                        {o.excluded ? tr("Wieder einbeziehen") : tr("Ausschließen")}
                      </Button>
                      <Button small variant="ghost" icon="trash" title={tr("Löschen")} onClick={() => void removeObservation(o)} />
                    </div>
                  ))}
                </div>
              ) : null}

              <div className="garage-bar garage-actions">
                <Check checked={includeRawExport} onChange={setIncludeRawExport}>
                  {tr("Rohwerte in JSON-Export einschließen")}
                </Check>
                <Button variant="ghost" icon="download" onClick={() => void exportData("json")}>
                  {tr("Als JSON exportieren")}
                </Button>
                <Button variant="ghost" icon="download" onClick={() => void exportData("jsonl")}>
                  {tr("Als JSONL exportieren")}
                </Button>
                <Button variant="ghost" icon="trash" onClick={() => void clearAllObservations()}>
                  {tr("Daten dieser Kurve löschen")}
                </Button>
              </div>
            </div>
          )}
        </Card>
      ) : null}
    </div>
  );
}
