// The override chains of one car: ordered stages per target value. The user
// adds stages, moves them up or down, switches them off and on, and removes
// them. A change that would create a cycle is refused with the cycle path,
// and the previous chains stay. Each stage shows its last input and output.
import { useEffect, useMemo, useState } from "react";
import { call, on } from "../../api";
import type { CustomRow, GarageCar, GarageLocalHelper } from "../../api";
import { Button, Check, Note } from "../../components/ui";
import { translator } from "../../i18n";
import { carValue } from "../../state/carAccess";
import { carKey, setFuelData, setOwnValues } from "../../state/garage";
import {
  cleanOwnValues,
  loadPackSources,
  refOf,
  useImported,
  type ChainStage,
  type OwnValues,
} from "../../state/ownValues";
import { detectLegacySelfRefInFormula, moveChainStage, removeChainStage, toggleChainStage, upsertChainStage } from "../../state/chainEditing";

const tr = translator("caruspex::GaragePage");

const TARGETS = ["pid:012F", "pid:010D", "pid:0105", "spn:184", "spn:185", "val:FuelRate", "val:FuelEconomy", "val:FuelEconomyInstant", "val:FuelRemaining", "val:DistanceToEmpty"];

function targetLabel(target: string): string {
  if (target.startsWith("pid:")) return "[" + target.slice(4) + "]";
  if (target.startsWith("spn:")) return "spn{" + target.slice(4) + "}";
  if (target.startsWith("val:")) return "val{" + target.slice(4) + "}";
  return target;
}

const shown = (v: number | null | undefined) => (typeof v === "number" && Number.isFinite(v) ? String(Math.round(v * 1000) / 1000) : tr("keine Daten"));

type Trace = { id: string; input: number | null; output: number | null };

export function ChainsTab({ car }: { car: GarageCar }) {
  const id = carKey(car);
  const values = useMemo(() => cleanOwnValues(carValue("OwnValues", car)), [car]);
  const imported = useImported();
  const [packSources, setPackSources] = useState<CustomRow[]>([]);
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
  const [editing, setEditing] = useState<string | null>(null);
  const [traces, setTraces] = useState<Record<string, Trace[]>>({});

  useEffect(() => {
    let alive = true;
    void loadPackSources().then((rows) => {
      if (alive) setPackSources(rows);
    });
    return () => {
      alive = false;
    };
  }, [id]);

  const allSources = useMemo(() => {
    const seen = new Set<string>();
    const out: CustomRow[] = [];
    for (const r of [...imported, ...packSources]) {
      const ref = refOf(r);
      if (seen.has(ref)) continue;
      seen.add(ref);
      out.push(r);
    }
    return out;
  }, [imported, packSources]);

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
    resetEditor();
  }, [id]);

  useEffect(() => {
    return on("chain_stages", (e) => {
      setTraces((prev) => ({ ...prev, [e.target]: e.stages }));
    });
  }, []);

  const targets = [...new Set([...TARGETS, ...Object.keys(values.chains)])];
  const stages = values.chains[target] ?? [];
  const trace = traces[target] ?? [];

  // Saves only when the change creates no cycle; otherwise the previous
  // chains stay and the cycle path is shown.
  const save = async (next: OwnValues) => {
    const chains: Record<string, unknown[]> = {};
    const byRef = new Map(allSources.map((r) => [refOf(r), r]));
    for (const [key, list] of Object.entries(next.chains)) {
      chains[key] = list.map((st) => ({
        id: st.id,
        owner: st.owner,
        formula: st.formula ?? "",
        helpers: st.helpers ?? [],
        key: (st.source && byRef.get(st.source)?.key) || 0,
        factor: st.factor,
        offset: st.offset,
        enabled: st.enabled,
        keepState: !!st.keepState,
      }));
    }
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

  const addStage = () => {
    const text = formula.trim();
    if (!text && !source) return;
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
      ...(!text && source ? { source } : {}),
      factor,
      offset,
      enabled: before?.enabled ?? true,
      ...(keepState ? { keepState: true } : {}),
      ...(allHelpers.length > 0 ? { helpers: allHelpers } : {}),
    };
    const usesInput = /INPUT\s*\(/i.test(text) || allHelpers.some((h) => /INPUT\s*\(/i.test(h.equation));
    void save(upsertChainStage(values, target, stage, usesInput ? "end" : "start"));
    resetEditor();
  };

  const addTarget = () => {
    const text = newTarget.trim();
    if (!/^(pid:[0-9A-Fa-f]{2,4}|spn:\d+|val:.+)$/.test(text)) return;
    setTarget(text);
    setNewTarget("");
  };

  return (
    <div className="garage-chains">
      <h3>{tr("Override-Ketten")}</h3>
      <p>{tr("Jede Stufe liefert einen Wert oder verändert mit INPUT() den Wert der Stufe davor. Die Reihenfolge bestimmst du hier.")}</p>
      <label>
        {tr("Zielwert")}
        <select className="input" value={target} onChange={(e) => setTarget(e.target.value)}>
          {targets.map((x) => (
            <option key={x} value={x}>
              {targetLabel(x)}
            </option>
          ))}
        </select>
      </label>
      <label>
        {tr("Anderer Zielwert")}
        <input className="input" value={newTarget} onChange={(e) => setNewTarget(e.target.value)} placeholder="pid:0105" />
      </label>
      <Button small onClick={addTarget}>
        {tr("Zielwert wählen")}
      </Button>

      {stages.length === 0 ? <p>{tr("Für diesen Wert gibt es noch keine Stufe.")}</p> : null}
      <ol>
        {stages.map((s, i) => {
          const seen = trace.find((x) => x.id === s.id);
          return (
            <li key={s.id}>
              <span>
                {i + 1}. {s.formula || s.source || s.id} <small>({s.owner})</small>
                {s.factor !== 1 || s.offset !== 0 ? <small> (*{s.factor} + {s.offset})</small> : null}
                {s.keepState ? <small> [{tr("Zustand behalten")}]</small> : null}
                {s.helpers && s.helpers.length > 0 ? <small> [{tr("Hilfswerte")}: {s.helpers.map((h) => h.name).join(", ")}]</small> : null}
              </span>
              {s.enabled && seen ? (
                <small>
                  {" "}
                  {tr("Eingang")}: {shown(seen.input)}, {tr("Ausgang")}: {shown(seen.output)}
                </small>
              ) : null}
              <Check checked={s.enabled} onChange={(on) => void save(toggleChainStage(values, target, s.id, on))}>
                {tr("Aktiv")}
              </Check>
              <Button small disabled={i === 0} onClick={() => void save(moveChainStage(values, target, s.id, -1))}>
                {tr("Nach oben")}
              </Button>
              <Button small disabled={i === stages.length - 1} onClick={() => void save(moveChainStage(values, target, s.id, 1))}>
                {tr("Nach unten")}
              </Button>
              <Button
                small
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
              <Button small onClick={() => void save(removeChainStage(values, target, s.id))}>
                {tr("Entfernen")}
              </Button>
              {s.formula && detectLegacySelfRefInFormula(target, s.formula) ? <Note tone="var(--warn)">{tr("Diese Stufe liest ihren eigenen Zielwert. Das wird wie INPUT() gelesen. Schreib INPUT() statt des Zielwerts.")}</Note> : null}
            </li>
          );
        })}
      </ol>

      <label>
        {tr("Formel der Stufe")}
        <input className="input" value={formula} onChange={(e) => setFormula(e.target.value)} placeholder="SLEW(0.05:INPUT())" />
      </label>
      <label>
        {tr("Quelle der Stufe")}
        <select className="input" value={source} onChange={(e) => setSource(e.target.value)}>
          <option value="">{tr("keine")}</option>
          {allSources.map((r) => (
            <option key={refOf(r)} value={refOf(r)}>
              {r.pack ? r.name + " (" + r.pack + ")" : r.name}
            </option>
          ))}
        </select>
      </label>
      <label>
        {tr("Faktor")}
        <input className="input" type="number" step="any" value={factorText} onChange={(e) => setFactorText(e.target.value)} />
      </label>
      <label>
        {tr("Versatz")}
        <input className="input" type="number" step="any" value={offsetText} onChange={(e) => setOffsetText(e.target.value)} />
      </label>
      <Check checked={keepState} onChange={setKeepState}>
        {tr("Zustand behalten")}
      </Check>

      <div className="garage-chain-helpers">
        <h4>{tr("Hilfswerte")}</h4>
        {helpers.length > 0 ? (
          <ul>
            {helpers.map((h) => (
              <li key={h.name}>
                <span>
                  {h.name} = {h.equation}
                  {h.keepState ? <small> [{tr("Zustand behalten")}]</small> : null}
                </span>
                <Button small onClick={() => setHelpers((prev) => prev.filter((x) => x.name !== h.name))}>
                  {tr("Entfernen")}
                </Button>
              </li>
            ))}
          </ul>
        ) : null}
        <label>
          {tr("Name des Hilfswerts")}
          <input className="input" value={helperName} onChange={(e) => setHelperName(e.target.value)} placeholder="smoothed" />
        </label>
        <label>
          {tr("Formel des Hilfswerts")}
          <input className="input" value={helperEq} onChange={(e) => setHelperEq(e.target.value)} placeholder="EWMAF(0.05:INPUT())" />
        </label>
        <Check checked={helperKeep} onChange={setHelperKeep}>
          {tr("Zustand behalten")}
        </Check>
        <Button small onClick={addHelper}>
          {tr("Hilfswert hinzufügen")}
        </Button>
      </div>

      <Button onClick={addStage}>{editing ? tr("Stufe speichern") : tr("Stufe hinzufügen")}</Button>
      {cycle ? (
        <Note tone="var(--warn)">
          {tr("Nicht gespeichert, die Änderung ergibt einen Kreis:")} {cycle}
        </Note>
      ) : null}
    </div>
  );
}

export function FuelDataSettings({ car }: { car: GarageCar }) {
  const id = carKey(car);
  const values = cleanOwnValues(carValue("OwnValues", car));
  return (
    <div className="garage-fuel-data">
      <Check checked={values.collectFuelData === true} onChange={(on) => setFuelData(id, { collectFuelData: on })}>
        {tr("Kraftstoff- und Streckendaten sammeln")}
      </Check>
      <Check checked={values.integratorOff !== true} onChange={(on) => setFuelData(id, { integratorOff: !on })}>
        {tr("Kraftstoff und Strecke mitrechnen")}
      </Check>
      <div>
        <Button small onClick={() => void call("fuel_economy_reset", { scope: "since_reset", car: id })}>
          {tr("Seit dem letzten Zurücksetzen zurücksetzen")}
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
