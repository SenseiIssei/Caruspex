// Operations of the Garage chain editor and of stand-ins saved as chain stages. Loaded only when needed.
import type { CustomRow, GarageFuelSource, PidInfo } from "../api";
import { isStandInStage, pidOfTarget, pidTargetKey } from "./garage";
import { DEFINITION_OWNER, definitionsFirst, refOf, type ChainStage, type OwnValues, type StandIn } from "./ownValues";

/** Inserts or updates a stage in `target`'s chain. Updating an existing stage
 *  (matched by id) preserves the user-chosen position in the list. */
export function upsertChainStage(
  values: OwnValues,
  target: string,
  stage: ChainStage,
  initialPosition: "start" | "end" = "end",
): OwnValues {
  const existing = values.chains[target] ?? [];
  const idx = existing.findIndex((s) => s.id === stage.id);
  const next =
    idx >= 0
      ? existing.map((s, i) => (i === idx ? stage : s))
      : initialPosition === "start"
        ? [stage, ...existing]
        : [...existing, stage];
  return { ...values, chains: definitionsFirst({ ...values.chains, [target]: next }) };
}

/** Same target forms and same first value of a standard PID as the worker
 *  uses when it leaves out a chain on a PID that answers with text. */
export function isTextChainTarget(target: string, pids: readonly PidInfo[]): boolean {
  if (!target.startsWith("pid:")) return false;
  const hex = target.slice(4);
  const digits = hex.length <= 2 ? hex : hex.length === 4 && hex.startsWith("01") ? hex.slice(2) : "";
  if (!/^\+?[0-9A-Fa-f]+$/.test(digits)) return false;
  const pid = Number.parseInt(digits, 16);
  return pids.find((p) => p.pid === pid)?.isText === true;
}

/** The values a stage can take, each once. A chain asks on its own, so never
 *  one of a unit that can set off the alarm. */
export const chainSources = (rows: CustomRow[]): CustomRow[] =>
  [...new Map(rows.filter((r) => !r.alarm).map((r) => [refOf(r), r])).values()];

function uniqueId(list: readonly ChainStage[], base: string): string {
  let id = base;
  for (let n = 2; list.some((s) => s.id === id); n++) id = base + "-" + n;
  return id;
}

/** Moves stage `id` up (-1) or down (+1) in `target`'s chain. A stage of an
 *  imported definition stays first, so no other stage moves above it (#720). */
export function moveChainStage(values: OwnValues, target: string, id: string, delta: -1 | 1): OwnValues {
  const list = values.chains[target];
  if (!list) return values;
  const idx = list.findIndex((s) => s.id === id);
  const to = idx + delta;
  if (idx < 0 || to < 0 || to >= list.length) return values;
  if (list[idx].owner !== DEFINITION_OWNER && list[to].owner === DEFINITION_OWNER) return values;
  const next = [...list];
  [next[idx], next[to]] = [next[to], next[idx]];
  return { ...values, chains: definitionsFirst({ ...values.chains, [target]: next }) };
}

/** Enables or disables a stage without removing it or changing its order. */
export function toggleChainStage(values: OwnValues, target: string, id: string, enabled: boolean): OwnValues {
  const list = values.chains[target];
  if (!list) return values;
  const next = list.map((s): ChainStage => {
    if (s.id !== id) return s;
    if (!isStandInStage(s)) return { ...s, enabled };
    const { standInMode: _mode, ...rest } = s;
    // Switching a stage by hand is an explicit choice, whatever the car has.
    return enabled ? { ...rest, enabled, standInMode: "always" } : { ...rest, enabled };
  });
  return { ...values, chains: { ...values.chains, [target]: next } };
}

/** Removes a stage from `target`'s chain. */
export function removeChainStage(values: OwnValues, target: string, id: string): OwnValues {
  const list = values.chains[target];
  if (!list) return values;
  const next = list.filter((s) => s.id !== id);
  const chains = { ...values.chains };
  if (next.length === 0) delete chains[target];
  else chains[target] = next;
  return { ...values, chains };
}

/** Detects a direct legacy self-reference to `target` in a stage formula
 *  (ignoring single-quoted text and RAW(...)), for inline editor warnings. */
export function detectLegacySelfRefInFormula(target: string, formula: string): boolean {
  const stripped = formula.replace(/'[^']*'/g, "''").replace(/\braw\s*\([^)]*\)/gi, "");
  if (target.startsWith("pid:")) {
    const hex = target.slice(4).toUpperCase();
    const short = hex.startsWith("01") && hex.length === 4 ? hex.slice(2) : hex;
    const re = new RegExp("\\[\\s*(?:01)?" + short + "\\s*\\]", "i");
    return re.test(stripped);
  }
  if (target.startsWith("spn:")) {
    const spn = target.slice(4);
    const re = new RegExp("\\bspn\\{\\s*" + spn + "\\s*\\}", "i");
    return re.test(stripped);
  }
  if (target.startsWith("val:")) {
    const name = target.slice(4).replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    const re = new RegExp("\\bval\\{\\s*" + name + "\\s*\\}", "i");
    return re.test(stripped);
  }
  return false;
}

export function valueStandIn(values: OwnValues, ref: string): StandIn | undefined {
  for (const [target, list] of Object.entries(values.chains)) {
    const pid = pidOfTarget(target);
    if (!Number.isInteger(pid)) continue;
    const st = list.find((s) => isStandInStage(s) && s.source === ref);
    if (st) return { pid, value: ref, always: st.standInMode ? st.standInMode === "always" : st.enabled };
  }
  return undefined;
}

/** The value dialog writes chain stages: one stand-in per PID and one PID per
 *  value. Other stages made in the chain editor stay untouched. */
export function setValueStandIn(values: OwnValues, ref: string, pid: number, always: boolean, carPids: readonly number[]): OwnValues {
  const target = pid >= 0 ? pidTargetKey(pid) : "";
  const chains: OwnValues["chains"] = {};
  const previous = target ? (values.chains[target] ?? []).find(isStandInStage) : undefined;
  const position = target ? Math.max(0, (values.chains[target] ?? []).findIndex(isStandInStage)) : 0;
  for (const [key, list] of Object.entries(values.chains)) {
    chains[key] = list.filter((s) => !(isStandInStage(s) && (s.source === ref || key === target)));
  }
  if (pid >= 0) {
    const list = [...(chains[target] ?? [])];
    const same = previous?.source === ref ? previous : undefined;
    list.splice(Math.min(position, list.length), 0, {
      ...(same ?? {}),
      id: previous && previous.id && !list.some((s) => s.id === previous.id) ? previous.id : uniqueId(list, "stand-in"),
      owner: same?.owner ?? "user",
      source: ref,
      factor: same?.factor ?? 1,
      offset: same?.offset ?? 0,
      enabled: always || (carPids.length > 0 && !carPids.includes(pid)),
      standInMode: always ? "always" : "missing",
    });
    chains[target] = list;
  }
  for (const key of Object.keys(chains)) if (chains[key]!.length === 0) delete chains[key];
  return { ...values, chains };
}

function canonical(stage: ChainStage): string {
  return JSON.stringify(Object.entries(stage).sort(([a], [b]) => a.localeCompare(b)));
}

/** The detected manufacturer fuel source as a stage. Litres and gallons use
 *  the current tank size of the car. */
export function syncFuelSourceChain(
  values: OwnValues,
  fuel: GarageFuelSource | undefined,
  sourceRef: string,
): OwnValues {
  const target = "pid:012F";
  const existing = values.chains[target] ?? [];
  const idx = existing.findIndex((s) => s.owner === "fuel_detect");
  const chains = { ...values.chains };
  const unit = (fuel?.unit ?? "").toLowerCase();
  const supported = !!fuel && !fuel.standard && !!fuel.pack && !!fuel.request && !!sourceRef && (unit === "%" || unit === "l" || unit === "gal");
  if (!supported) {
    if (idx < 0) return values;
    const rest = existing.filter((_, i) => i !== idx);
    if (rest.length > 0) chains[target] = rest;
    else delete chains[target];
    return { ...values, chains };
  }
  const active = fuel.enabled === true && !fuel.needsConfirmation;
  if (!active && idx < 0) return values;
  // A stand-in the owner chose wins over the detected source, as before.
  const manual = existing.some(isStandInStage);
  const formula = unit === "l" ? "INPUT() * 100 / car{TankCapacity}" : unit === "gal" ? "INPUT() * 378.5411784 / car{TankCapacity}" : undefined;
  const previous = idx >= 0 ? existing[idx] : undefined;
  const base: ChainStage = previous
    ? previous
    : { id: uniqueId(existing, "fuel-source-012F"), owner: "fuel_detect", factor: 1, offset: 0, enabled: true };
  const { formula: _formula, ...withoutFormula } = base;
  const stage: ChainStage = {
    ...withoutFormula,
    source: sourceRef,
    ...(formula ? { formula } : {}),
    enabled: active && !manual,
  };
  if (previous && canonical(previous) === canonical(stage)) return values;
  chains[target] = idx >= 0 ? existing.map((s, i) => (i === idx ? stage : s)) : [stage, ...existing];
  return { ...values, chains };
}
