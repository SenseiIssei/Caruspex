// The override chains of one car: ordered stages per target value. The user
// adds stages, moves them up or down, switches them off and on, and removes
// them. A change that would create a cycle is refused with the cycle path,
// and the previous chains stay. Each stage shows its last input and output.
import { useEffect, useMemo, useState } from "react";
import { call, on } from "../../api";
import type { CustomRow, GarageCar, GarageLocalHelper, PidInfo } from "../../api";
import { Button, Check, Note, Select, TextInput } from "../../components/ui";
import { localeNumber, translator } from "../../i18n";
import { carValue } from "../../state/carAccess";
import { carKey, setFuelData, setOwnValues } from "../../state/garage";
import { changeFuelStage } from "../../state/fuelSourceState";
import {
  DEFINITION_OWNER,
  cleanOwnValues,
  definitionOverrides,
  definitionStageSkipped,
  loadPackSources,
  refOf,
  shownChainStages,
  useImported,
  type ChainStage,
  type OwnValues,
} from "../../state/ownValues";
import { chainSources, isTextChainTarget, detectLegacySelfRefInFormula, moveChainStage, removeChainStage, toggleChainStage, upsertChainStage } from "../../state/chainEditing";
import { derivedRows } from "../../state/derivedCatalog";

const tr = translator("caruspex::GaragePage");

const TARGETS = ["pid:012F", "pid:010D", "pid:0105", "spn:184", "spn:185", "val:FuelRate", "val:FuelEconomy", "val:FuelEconomyInstant", "val:FuelRemaining", "val:DistanceToEmpty"];

function targetCode(target: string): string {
  if (target.startsWith("pid:")) return "[" + target.slice(4) + "]";
  if (target.startsWith("spn:")) return "spn{" + target.slice(4) + "}";
  if (target.startsWith("val:")) return "val{" + target.slice(4) + "}";
  return target;
}

const shown = (v: number | null | undefined) => (typeof v === "number" && Number.isFinite(v) ? localeNumber(v, Math.abs(v) < 10 ? 2 : 1) : tr("keine Daten"));

type Trace = { id: string; input: number | null; output: number | null };

// The chains as the backend checks them.
function forCheck(values: OwnValues, sources: CustomRow[]): Record<string, unknown[]> {
  const byRef = new Map(sources.map((r) => [refOf(r), r.key]));
  return Object.fromEntries(
    Object.entries(values.chains).map(([target, list]) => [
      target,
      list.map((st) => ({ ...st, formula: st.formula ?? "", helpers: st.helpers ?? [], key: (st.source && byRef.get(st.source)) || 0 })),
    ]),
  );
}

export function ChainsTab({ car }: { car: GarageCar }) {
  const id = carKey(car);
  const values = useMemo(() => cleanOwnValues(carValue("OwnValues", car)), [car]);
  const imported = useImported();
  const [packSources, setPackSources] = useState<CustomRow[]>([]);
  const [pidNames, setPidNames] = useState<Record<string, string>>({});
  const [pids, setPids] = useState<PidInfo[]>([]);
  const [refusedTarget, setRefusedTarget] = useState("");
  const [pidError, setPidError] = useState("");
  const [target, setTarget] = useState("pid:012F");
  const [newTarget, setNewTarget] = useState("");
  const [formula, setFormula] = useState("");
  const [source, setSource] = useState("");
  const [factorText, setFactorText] = useState("1");
  const [offsetText, setOffsetText] = useState("0");
  const [keepState, setKeepState] = useState(false);
  const [helpers, setHelpers] = useState<GarageLocalHelper[]>([]);
  const [helperName, setHelperName] = useState("");
  const [helperEq, setHelperEq] = useState("");
  const [helperKeep, setHelperKeep] = useState(false);
  const [cycle, setCycle] = useState("");
  const [resting, setResting] = useState("");
  const [editing, setEditing] = useState<string | null>(null);
  const [traces, setTraces] = useState<Record<string, Trace[]>>({});

  useEffect(() => {
    let alive = true;
    void loadPackSources().then((rows) => {
      if (alive) setPackSources(rows);
    });
    void call("pid_table")
      .then((rows) => {
        if (!alive || !rows) return;
        const names: Record<string, string> = {};
        for (const row of rows) names["pid:01" + row.pid.toString(16).toUpperCase().padStart(2, "0")] ??= row.name;
        setPidNames(names);
        setPids(rows);
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [id]);

  const allSources = useMemo(() => chainSources([...imported, ...packSources]), [imported, packSources]);
  // Imported definitions offered as the first stage of a standard PID,
  // switched off until the owner switches one on (#720).
  const overrides = useMemo(() => definitionOverrides(values, imported), [values, imported]);
  const offered = overrides.filter((o) => o.target === target);

  const resetEditor = () => {
    setFormula("");
    setSource("");
    setFactorText("1");
    setOffsetText("0");
    setKeepState(false);
    setHelpers([]);
    setHelperName("");
    setHelperEq("");
    setHelperKeep(false);
    setEditing(null);
  };

  useEffect(() => {
    setCycle("");
    setRefusedTarget("");
    setPidError("");
    resetEditor();
  }, [id]);

  useEffect(() => {
    return on("chain_stages", (e) => {
      setTraces((prev) => ({ ...prev, [e.target]: e.stages }));
    });
  }, []);

  const targetLabel = (key: string): string => {
    const name = pidNames[key] ?? derivedRows().find((row) => "val:" + row.name === key)?.label;
    return name ? `${name} ${targetCode(key)}` : targetCode(key);
  };
  const targets = [...new Set([...TARGETS, ...Object.keys(values.chains), ...overrides.map((o) => o.target)])];
  const stored = values.chains[target] ?? [];
  const stages = shownChainStages(stored, offered);
  // The definitions come first, offered or stored, so "Move up" stops below them.
  const firstOwn = stages.findIndex((s) => s.owner !== DEFINITION_OWNER);
  const trace = traces[target] ?? [];

  const textTargets = [...new Set([...Object.keys(values.chains), target])]
    .filter((key) => isTextChainTarget(key, pids));
  const textTarget = isTextChainTarget(target, pids);

  // Chains from an import or a backup can read each other as well.
  useEffect(() => {
    let alive = true;
    void call("check_override_chains", { chains: forCheck(values, allSources) })
      .catch(() => null)
      .then((path) => {
        if (alive) setResting(path ?? "");
      });
    return () => {
      alive = false;
    };
  }, [values, allSources]);

  const loadPids = async (): Promise<PidInfo[]> => {
    if (pids.length > 0) return pids;
    const rows = await call("pid_table");
    if (!Array.isArray(rows)) throw new Error("pid_table");
    setPids(rows);
    setPidError("");
    return rows;
  };

  // Saves only when the change creates no cycle; otherwise the previous
  // chains stay and the cycle path is shown.
  // Switching an offered definition on stores it as the first stage of the
  // chain; switching it off or removing it takes that stored stage out, and
  // the definition is offered again, switched off.
  const switchDefinitionStage = (stage: ChainStage, on: boolean) => {
    if (!on) {
      void save(removeChainStage(values, target, stage.id), true);
      return;
    }
    const list = values.chains[target] ?? [];
    if (list.some((s) => s.id === stage.id)) {
      void save(toggleChainStage(values, target, stage.id, true));
      return;
    }
    void save(upsertChainStage(values, target, { ...stage, enabled: true }, "start"));
  };

  const save = async (next: OwnValues, removing = false) => {
    if (!removing) {
      const changed = Object.entries(next.chains)
        .filter(([key, list]) => key.startsWith("pid:") && list !== values.chains[key])
        .map(([key]) => key);
      if (changed.length > 0) {
        let rows: PidInfo[];
        try {
          rows = await loadPids();
        } catch (e) {
          setPidError(String(e));
          return;
        }
        const refused = changed.find((key) => isTextChainTarget(key, rows));
        if (refused !== undefined) {
          setRefusedTarget(refused);
          return;
        }
      }
    }
    const chains = forCheck(next, allSources);
    let path: string | null;
    try {
      path = await call("check_override_chains", { chains });
    } catch (e) {
      setCycle(String(e));
      return;
    }
    if (path) {
      setCycle(path);
      return;
    }
    setCycle("");
    setOwnValues(id, next);
  };

  const addHelper = () => {
    const name = helperName.trim();
    const equation = helperEq.trim();
    if (!name || !equation) return;
    setHelpers((prev) => [...prev.filter((h) => h.name !== name), { name, equation, ...(helperKeep ? { keepState: true } : {}) }]);
    setHelperName("");
    setHelperEq("");
    setHelperKeep(false);
  };

  const addStage = async () => {
    const text = formula.trim();
    if (!text && !source) return;
    if (target.startsWith("pid:")) {
      let rows: PidInfo[];
      try {
        rows = await loadPids();
      } catch (e) {
        setPidError(String(e));
        return;
      }
      if (isTextChainTarget(target, rows)) {
        setRefusedTarget(target);
        return;
      }
    }
    const before = editing ? stages.find((s) => s.id === editing) : undefined;
    const parsedFactor = Number(factorText);
    const parsedOffset = Number(offsetText);
    const factor = Number.isFinite(parsedFactor) ? parsedFactor : 1;
    const offset = Number.isFinite(parsedOffset) ? parsedOffset : 0;
    const pendingName = helperName.trim();
    const pendingEq = helperEq.trim();
    const allHelpers =
      pendingName && pendingEq
        ? [...helpers.filter((h) => h.name !== pendingName), { name: pendingName, equation: pendingEq, ...(helperKeep ? { keepState: true } : {}) }]
        : helpers;
    const stage: ChainStage = {
      id: editing ?? "user-" + Date.now().toString(36),
      owner: before?.owner ?? "user",
      ...(text ? { formula: text } : {}),
      ...((!text || before?.owner === "fuel_detect") && source ? { source } : {}),
      ...(!text && source && before?.standInMode ? { standInMode: before.standInMode } : {}),
      factor,
      offset,
      enabled: before?.enabled ?? true,
      ...(keepState ? { keepState: true } : {}),
      ...(allHelpers.length > 0 ? { helpers: allHelpers } : {}),
    };
    const usesInput = /INPUT\s*\(/i.test(text) || allHelpers.some((h) => /INPUT\s*\(/i.test(h.equation));
    void save(upsertChainStage(values, target, stage, usesInput || stages.length === 0 ? "end" : "start"));
    resetEditor();
  };

  const addTarget = async () => {
    const text = newTarget.trim();
    if (!/^(pid:[0-9A-Fa-f]{2,4}|spn:\d+|val:.+)$/.test(text)) return;
    if (text.startsWith("pid:")) {
      let rows: PidInfo[];
      try {
        rows = await loadPids();
      } catch (e) {
        setPidError(String(e));
        return;
      }
      if (isTextChainTarget(text, rows)) {
        setRefusedTarget(text);
        return;
      }
    }
    setRefusedTarget("");
    setTarget(text);
    setNewTarget("");
  };

  return (
    <div className="garage-tab garage-chains">
      <p className="hint">{tr("Jede Stufe liefert einen Wert oder verändert mit INPUT() den Wert der Stufe davor. Die Reihenfolge bestimmst du hier.")}</p>
      <div className="form-grid garage-form">
        <label htmlFor="chain-target">{tr("Zielwert")}</label>
        <div className="garage-form-control">
          <Select id="chain-target" value={target} onChange={(next) => { setRefusedTarget(""); setTarget(next); }} options={targets.map((x) => ({ value: x, label: targetLabel(x) }))} />
        </div>
      </div>

      {textTargets.map((key) => (
        <Note key={key} tone="var(--warn)">
          {textTargets.length > 1 || key !== target ? targetLabel(key) + ": " : null}
          {tr("Dieser Wert ist ein Text, eine Kette braucht eine Zahl.")}
        </Note>
      ))}
      {pidError ? <Note tone="var(--warn)">{pidError}</Note> : null}
      {resting && !cycle ? <Note tone="var(--warn)">{tr("Ketten, die sich im Kreis lesen, ruhen: %1", resting)}</Note> : null}
      {stages.length === 0 ? <p className="subtle">{tr("Für diesen Wert gibt es noch keine Stufe.")}</p> : null}
      <ol className="garage-stages">
        {stages.map((s, i) => {
          const seen = trace.find((x) => x.id === s.id);
          const source = s.source && (allSources.find((row) => refOf(row) === s.source)?.name ?? s.source);
          return (
            <li key={s.id}>
              <div className="garage-stage-text">
                <strong className={s.formula ? "ltr mono" : undefined}>{s.formula || source || s.id}</strong>
                <span className="small subtle">
                  {[
                    s.owner === DEFINITION_OWNER ? tr("aus der importierten Definition %1", s.source ? (imported.find((row) => refOf(row) === s.source)?.name ?? s.source) : "") : s.owner === "user" ? "" : s.owner,
                    s.factor !== 1 || s.offset !== 0 ? `× ${localeNumber(s.factor, 3)} + ${localeNumber(s.offset, 3)}` : "",
                    s.keepState ? tr("Zustand behalten") : "",
                    s.helpers && s.helpers.length > 0 ? `${tr("Hilfswerte")}: ${s.helpers.map((h) => h.name).join(", ")}` : "",
                    s.enabled && seen ? `${tr("Eingang")}: ${shown(seen.input)}, ${tr("Ausgang")}: ${shown(seen.output)}` : "",
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </span>
              </div>
              <div className="garage-bar">
                <Check
                  checked={s.enabled && !definitionStageSkipped(values, imported, s)}
                  disabled={textTarget}
                  onChange={(on) =>
                    s.owner === DEFINITION_OWNER ? switchDefinitionStage(s, on) : s.owner === "fuel_detect" ? changeFuelStage(id, on) : void save(toggleChainStage(values, target, s.id, on))
                  }
                >
                  {tr("Aktiv")}
                </Check>
                {stages.length > 1 && s.owner !== DEFINITION_OWNER ? (
                  <>
                    <Button small disabled={textTarget || i === 0 || i === firstOwn} onClick={() => void save(moveChainStage(values, target, s.id, -1))}>
                      {tr("Nach oben")}
                    </Button>
                    <Button small disabled={textTarget || i === stages.length - 1} onClick={() => void save(moveChainStage(values, target, s.id, 1))}>
                      {tr("Nach unten")}
                    </Button>
                  </>
                ) : null}
                {s.owner === DEFINITION_OWNER ? null : (
                <Button
                  small
                  disabled={textTarget}
                  onClick={() => {
                    setEditing(s.id);
                    setFormula(s.formula ?? "");
                    setSource(s.source ?? "");
                    setFactorText(String(s.factor));
                    setOffsetText(String(s.offset));
                    setKeepState(!!s.keepState);
                    setHelpers((s.helpers ?? []).map((h) => ({ name: h.name, equation: h.equation, ...(h.keepState ? { keepState: true } : {}) })));
                    setHelperName("");
                    setHelperEq("");
                    setHelperKeep(false);
                  }}
                >
                  {tr("Bearbeiten")}
                </Button>
                )}
                <Button
                  small
                  variant="ghost"
                  icon="trash"
                  onClick={() => (s.owner === DEFINITION_OWNER ? switchDefinitionStage(s, false) : s.owner === "fuel_detect" ? changeFuelStage(id, undefined) : void save(removeChainStage(values, target, s.id), true))}
                >
                  {tr("Entfernen")}
                </Button>
              </div>
              {s.formula && detectLegacySelfRefInFormula(target, s.formula) ? <Note tone="var(--warn)">{tr("Diese Stufe liest ihren eigenen Zielwert. Das wird wie INPUT() gelesen. Schreib INPUT() statt des Zielwerts.")}</Note> : null}
            </li>
          );
        })}
      </ol>

      <h3>{editing ? tr("Bearbeiten") : tr("Stufe hinzufügen")}</h3>
      <div className="form-grid garage-form">
        <label htmlFor="chain-formula">{tr("Formel der Stufe")}</label>
        <div className="garage-form-control">
          <TextInput id="chain-formula" value={formula} onChange={setFormula} placeholder="SLEW(0.05:INPUT())" />
        </div>
        <label htmlFor="chain-source">{tr("Quelle der Stufe")}</label>
        <div className="garage-form-control">
          <Select
            id="chain-source"
            value={source}
            onChange={setSource}
            options={[{ value: "", label: tr("keine") }, ...allSources.map((r) => ({ value: refOf(r), label: r.pack ? r.name + " (" + r.pack + ")" : r.name }))]}
          />
        </div>
        <label htmlFor="chain-factor">{tr("Faktor")}</label>
        <div className="garage-form-control">
          <TextInput id="chain-factor" type="number" step="any" value={factorText} onChange={setFactorText} />
        </div>
        <label htmlFor="chain-offset">{tr("Versatz")}</label>
        <div className="garage-form-control">
          <TextInput id="chain-offset" type="number" step="any" value={offsetText} onChange={setOffsetText} />
        </div>
      </div>
      <Check checked={keepState} onChange={setKeepState}>
        {tr("Zustand behalten")}
      </Check>

      <details className="fold" open={helpers.length > 0 || undefined}>
        <summary>{tr("Hilfswerte")}</summary>
        <div className="garage-tab">
          {helpers.map((h) => (
            <div key={h.name} className="garage-line">
              <span className="grow ltr mono">
                {h.name} = {h.equation}
                {h.keepState ? ` (${tr("Zustand behalten")})` : null}
              </span>
              <Button small variant="ghost" icon="trash" onClick={() => setHelpers((prev) => prev.filter((x) => x.name !== h.name))}>
                {tr("Entfernen")}
              </Button>
            </div>
          ))}
          <div className="form-grid garage-form">
            <label htmlFor="chain-helper">{tr("Name des Hilfswerts")}</label>
            <div className="garage-form-control">
              <TextInput id="chain-helper" value={helperName} onChange={setHelperName} placeholder="smoothed" />
            </div>
            <label htmlFor="chain-helper-formula">{tr("Formel des Hilfswerts")}</label>
            <div className="garage-form-control">
              <TextInput id="chain-helper-formula" value={helperEq} onChange={setHelperEq} placeholder="EWMAF(0.05:INPUT())" />
            </div>
          </div>
          <div className="garage-bar">
            <Check checked={helperKeep} onChange={setHelperKeep}>
              {tr("Zustand behalten")}
            </Check>
            <Button small onClick={addHelper}>
              {tr("Hilfswert hinzufügen")}
            </Button>
          </div>
        </div>
      </details>

      <div className="garage-bar">
        <Button variant="primary" disabled={textTarget} onClick={() => void addStage()}>
          {editing ? tr("Stufe speichern") : tr("Stufe hinzufügen")}
        </Button>
      </div>
      {cycle ? (
        <Note tone="var(--warn)">
          {tr("Nicht gespeichert, die Änderung ergibt einen Kreis:")} {cycle}
        </Note>
      ) : null}

      <details className="fold">
        <summary>{tr("Anderer Zielwert")}</summary>
        <div className="garage-bar">
          <TextInput aria-label={tr("Anderer Zielwert")} value={newTarget} onChange={(next) => { setNewTarget(next); setRefusedTarget(""); }} placeholder="pid:0105" />
          <Button small onClick={() => void addTarget()}>
            {tr("Zielwert wählen")}
          </Button>
        </div>
        {refusedTarget && isTextChainTarget(refusedTarget, pids) && !textTargets.includes(refusedTarget) ? (
          <Note tone="var(--warn)">{tr("Dieser Wert ist ein Text, eine Kette braucht eine Zahl.")}</Note>
        ) : null}
      </details>
    </div>
  );
}

export function FuelDataSettings({ car }: { car: GarageCar }) {
  const id = carKey(car);
  const values = cleanOwnValues(carValue("OwnValues", car));
  return (
    <div className="garage-tab garage-fuel-data">
      <Check checked={values.collectFuelData === true} onChange={(on) => setFuelData(id, { collectFuelData: on })}>
        {tr("Kraftstoff- und Streckendaten sammeln")}
      </Check>
      <Check checked={values.integratorOff !== true} onChange={(on) => setFuelData(id, { integratorOff: !on })}>
        {tr("Kraftstoff und Strecke mitrechnen")}
      </Check>
      <div className="garage-bar">
        <Button small onClick={() => void call("fuel_economy_reset", { scope: "since_reset", car: id })}>
          {tr("Zähler seit dem letzten Zurücksetzen auf null setzen")}
        </Button>
        <Button small onClick={() => void call("fuel_economy_reset", { scope: "all_time", car: id })}>
          {tr("Gesamtwerte zurücksetzen")}
        </Button>
        <Button small onClick={() => void call("fuel_economy_reset", { scope: "recent", car: id })}>
          {tr("Letzte Werte zurücksetzen")}
        </Button>
      </div>
    </div>
  );
}
