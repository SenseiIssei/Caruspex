// Curve visualization, calculation controls, and apply/rollback actions for
// one selected calibration curve.
import { useCallback, useEffect, useRef, useState } from "react";
import {
  call,
  type CalibrationCurveConfig,
  type CalibrationFitStatus,
  type CalibrationObservation,
} from "../../api";
import { confirm } from "../../components/Modal";
import { toast } from "../../components/Toast";
import { Button, Card, Check, Note, Pill, Select, StatusLine } from "../../components/ui";
import { translator } from "../../i18n";
import { calibrationCar, useGarage } from "../../state/garage";
import { CalibrationCharts } from "./CalibrationCharts";
import { changeCalibrationTable } from "./calibrationTableChange";
import { formatNum } from "./calibrationPresets";
import { cancelText } from "./shared";

const tr = translator("caruspex::CalibrationTab");

function methodLabel(m: string): string {
  switch (m) {
    case "mixed":
      return tr("Alle Daten kombiniert");
    case "integrated_rate":
      return tr("Fahrtdaten (integrierter Fluss)");
    case "measured_steps":
      return tr("Gemessene Schritte");
    case "reference_line":
      return tr("Gerade aus Referenzpunkten");
    case "reference_points":
      return tr("Referenzpunkte direkt als Tabelle");
    default:
      return tr("Automatisch");
  }
}

/** Why an applied fuel curve is not used for the fuel level 012F, if it is not. */
function notInEffectText(why: { reason: string; detail: string }): string {
  switch (why.reason) {
    case "standIn":
      return tr("Die verwendete Kraftstoffkurve wird für den Tankfüllstand (012F) nicht verwendet, weil „%1“ als Standardwert für den Tankfüllstand verwendet wird und einen anderen Wert liest. Entferne diesen Standardwert oder ändere ihn so, dass er den Sensor der Kurve liest.", why.detail);
    case "otherCurve":
      return tr("Diese verwendete Kraftstoffkurve wird für den Tankfüllstand (012F) nicht verwendet, weil dafür die verwendete Kurve „%1“ gilt.", why.detail);
    case "noTable":
      return tr("Die verwendete Kraftstoffkurve wird für den Tankfüllstand (012F) nicht verwendet, weil ihre Tabelle nicht mehr in der Garage steht.");
    case "sensor":
      return tr("Die verwendete Kraftstoffkurve wird für den Tankfüllstand (012F) nicht verwendet, weil ihr Sensor nicht als Quelle für 012F gelesen werden kann.");
    case "off":
      return tr("Die verwendete Kraftstoffkurve wird für den Tankfüllstand (012F) nicht verwendet, weil ihr Sensor für dieses Auto ausgeschaltet ist.");
    default:
      return tr("Die verwendete Kraftstoffkurve wird für den Tankfüllstand (012F) nicht verwendet, weil ihr Sensor nicht gelesen wird.");
  }
}

function reliabilityWord(score: number): string {
  if (score >= 75) return tr("Gut");
  if (score >= 45) return tr("Mittel");
  return tr("Vorläufig");
}

export function CalibrationFitCard({
  carId,
  curve,
  observations,
  onTableChanged,
}: {
  carId: string;
  curve: CalibrationCurveConfig;
  observations: CalibrationObservation[];
  onTableChanged?: () => void;
}) {
  const [status, setStatus] = useState<CalibrationFitStatus | null>(null);
  const [method, setMethod] = useState<string>("auto");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>("");
  // Stays when reading the state again after the garage went back.
  const [actionError, setActionError] = useState<string>("");
  // A stand-in for 012F added or removed elsewhere changes whether an applied
  // fuel curve is used, so the state is read again when the Garage changes.
  const cars = useGarage((g) => g.cars);
  const curveKey = `${carId}\0${curve.name}`;
  const activeKeyRef = useRef(curveKey);
  // Counts what the buttons start. Reading the state again has a count of its
  // own: it also happens with every new observation while driving and must not
  // make a running calculation look outdated.
  const seqRef = useRef(0);
  const refreshRef = useRef(0);
  const mountedRef = useRef(true);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
    };
  }, []);

  useEffect(() => {
    activeKeyRef.current = curveKey;
    seqRef.current += 1;
    setStatus(null);
    setMethod("auto");
    setBusy(false);
    setError("");
    setActionError("");
  }, [curveKey]);

  const isCurrent = useCallback(
    (key: string, seq: number) =>
      mountedRef.current && activeKeyRef.current === key && seqRef.current === seq,
    [],
  );

  const refresh = useCallback(async () => {
    const key = curveKey;
    const seq = seqRef.current;
    const turn = ++refreshRef.current;
    const stale = () => !isCurrent(key, seq) || refreshRef.current !== turn;
    try {
      const st = await call("calibration_fit_state", { carId, car: calibrationCar(carId), curveName: curve.name });
      if (stale()) return;
      setStatus(st);
      setError("");
    } catch (e) {
      if (stale()) return;
      setError(String(e));
    }
  }, [carId, curve.name, curveKey, isCurrent]);

  useEffect(() => {
    void refresh();
  }, [refresh, observations.length, cars]);

  const toggleFit = async (next: boolean) => {
    const key = curveKey;
    const seq = seqRef.current;
    try {
      await call("calibration_set_fit", { carId, curveName: curve.name, fit: next });
      if (!isCurrent(key, seq)) return;
      await refresh();
    } catch (e) {
      if (!isCurrent(key, seq)) return;
      setError(String(e));
    }
  };

  const calculateNow = async () => {
    const key = curveKey;
    const seq = ++seqRef.current;
    setBusy(true);
    setError("");
    try {
      const st = await call("calibration_calculate_now", {
        carId,
        car: calibrationCar(carId),
        curveName: curve.name,
        method: method === "auto" ? null : method,
      });
      if (!isCurrent(key, seq)) return;
      refreshRef.current += 1;
      setStatus(st);
      toast(tr("Kurve berechnet"));
    } catch (e) {
      if (!isCurrent(key, seq)) return;
      setError(String(e));
    } finally {
      if (isCurrent(key, seq)) setBusy(false);
    }
  };

  const applyProposal = async () => {
    const key = curveKey;
    const hadTable = Boolean(status?.activeTable && status.activeTable.length > 0);
    const body = hadTable
      ? tr("Diese Funktion ist experimentell. Die bisherige Tabelle wird als Kopie behalten, damit du jederzeit zurückgehen kannst.")
      : tr("Diese Funktion ist experimentell. Die berechnete Tabelle wird für diese Kurve verwendet und kann jederzeit wieder entfernt werden.");
    const ok = await confirm({
      title: tr("Diese Kurve verwenden?"),
      text: [body, ...(status?.proposal?.warnings ?? [])].join("\n\n"),
      confirm: tr("Diese Kurve verwenden"),
      cancel: cancelText(),
    });
    const car = calibrationCar(carId);
    if (!ok || !car || !mountedRef.current || activeKeyRef.current !== key) return;
    const seq = ++seqRef.current;
    setBusy(true);
    setActionError("");
    try {
      // Saved into the garage in any case, also when another card is shown
      // by now. The curve counts as applied only after that save.
      const changed = await changeCalibrationTable("apply", carId, curve.name);
      if (!isCurrent(key, seq)) return;
      await refresh();
      if (!changed || !isCurrent(key, seq)) return;
      toast(tr("Kurve übernommen"));
      onTableChanged?.();
    } catch (e) {
      if (!isCurrent(key, seq)) {
        toast(String(e), "error");
        return;
      }
      setActionError(String(e));
    } finally {
      if (isCurrent(key, seq)) setBusy(false);
    }
  };

  const discardProposal = async () => {
    const key = curveKey;
    const seq = ++seqRef.current;
    setBusy(true);
    try {
      const st = await call("calibration_discard_proposal", { carId, car: calibrationCar(carId), curveName: curve.name });
      if (!isCurrent(key, seq)) return;
      setStatus(st);
    } catch (e) {
      if (!isCurrent(key, seq)) return;
      setError(String(e));
    } finally {
      if (isCurrent(key, seq)) setBusy(false);
    }
  };

  const rollback = async () => {
    const car = calibrationCar(carId);
    if (!car) return;
    const key = curveKey;
    const seq = ++seqRef.current;
    setBusy(true);
    setActionError("");
    try {
      const changed = await changeCalibrationTable("restore", carId, curve.name);
      if (!isCurrent(key, seq)) return;
      await refresh();
      if (!changed || !isCurrent(key, seq)) return;
      toast(tr("Vorheriger Zustand wiederhergestellt"));
      onTableChanged?.();
    } catch (e) {
      if (!isCurrent(key, seq)) {
        toast(String(e), "error");
        return;
      }
      setActionError(String(e));
    } finally {
      if (isCurrent(key, seq)) setBusy(false);
    }
  };

  const prop = status?.proposal ?? null;
  const methodOptions = [
    { value: "auto", label: methodLabel("auto") },
    ...(status?.availableMethods ?? []).map((m) => ({ value: m, label: methodLabel(m) })),
  ];

  return (
    <Card title={tr("Kurve berechnen und verwenden")}>
      <div className="garage-cal-stack" style={{ display: "grid", gap: "12px" }}>
        {prop || (status?.activeTable && status.activeTable.length >= 2) ? (
          <CalibrationCharts
            activeTable={status?.activeTable}
            proposal={prop}
            observations={observations}
            xUnit={curve.x.unit}
            yUnit={curve.outputUnit}
            trustedRange={curve.trustedRange}
          />
        ) : (
          <p className="small muted">{tr("Noch keine Kurve berechnet. Sammle Daten und starte die Berechnung.")}</p>
        )}

        {prop ? (
          <div className="garage-line small" style={{ flexWrap: "wrap", gap: "8px" }}>
            <Pill tone={prop.reliability.score >= 75 ? "var(--ok, #16a34a)" : prop.reliability.score >= 45 ? "var(--warn, #d97706)" : "var(--bad, #dc2626)"}>
              {tr("Zuverlässigkeit: %1/100 (%2)", String(Math.round(prop.reliability.score)), reliabilityWord(prop.reliability.score))}
            </Pill>
            <span>{tr("Abdeckung: %1 %", String(Math.round(prop.reliability.visitedFraction * 100)))}</span>
            {prop.estimatedCapacity != null ? (
              <span>{tr("Geschätzte Kapazität: %1 %2", formatNum(prop.estimatedCapacity, 1), curve.capacity?.unit ?? curve.rate?.integratedUnit ?? "")}</span>
            ) : null}
          </div>
        ) : null}

        {prop?.capacityDisagreement ? <Note tone="warn">{prop.capacityDisagreement}</Note> : null}

        {prop?.warnings && prop.warnings.length > 0 ? (
          <Note tone="warn">
            {prop.warnings.map((w, i) => (
              <div key={i}>{w}</div>
            ))}
          </Note>
        ) : null}

        {status?.notInEffect ? <Note tone="warn">{notInEffectText(status.notInEffect)}</Note> : null}

        <div className="garage-bar garage-actions" style={{ flexWrap: "wrap", gap: "8px", alignItems: "center" }}>
          <Select value={method} onChange={setMethod} options={methodOptions} />
          <Button disabled={busy} onClick={() => void calculateNow()}>
            {busy ? tr("Berechnung läuft...") : tr("Jetzt berechnen")}
          </Button>
          <Check checked={Boolean(status?.fit)} onChange={(v) => void toggleFit(v)}>
            {tr("Kurve am Ende jeder Fahrt berechnen")}
          </Check>
        </div>

        <div className="garage-bar garage-actions" style={{ flexWrap: "wrap", gap: "8px" }}>
          {prop ? (
            <>
              <Button disabled={busy} onClick={() => void applyProposal()}>
                {tr("Diese Kurve verwenden")}
              </Button>
              <Button variant="ghost" disabled={busy} onClick={() => void discardProposal()}>
                {tr("Verwerfen")}
              </Button>
            </>
          ) : null}
          {status?.hasPreviousTable ? (
            <Button variant="ghost" disabled={busy} onClick={() => void rollback()}>
              {status.previousHadTable
                ? tr("Zur vorigen Tabelle zurück")
                : tr("Zum rohen Sensorwert zurück")}
            </Button>
          ) : null}
        </div>

        {status?.activeTable && status.activeTable.length >= 2 ? (
          <div className="small muted">
            {tr("Aktiv in Garage: Tabelle '%1' (%2 Punkte)", curve.name, String(status.activeTable.length))}
          </div>
        ) : null}

        {error ? <StatusLine tone="var(--bad)" text={error} /> : null}
        {actionError ? <StatusLine tone="var(--bad)" text={actionError} /> : null}
      </div>
    </Card>
  );
}
