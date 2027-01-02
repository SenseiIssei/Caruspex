// Operations of the Garage chain editor. Only the editor loads this module.
import type { CustomRow, PidInfo } from "../api";
import { refOf, type ChainStage, type OwnValues, type StandIn } from "./ownValues";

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
  return { ...values, chains: { ...values.chains, [target]: next } };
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

/** The own value that stands in for the PID of `target` so far. It has no
 *  place in the list of stages yet, but runs before the first one. */
export function standInOf(values: OwnValues, target: string): StandIn | undefined {
  const pid = target.startsWith("pid:01") ? Number.parseInt(target.slice(6), 16) : Number.NaN;
  const found = values.standIns.find((s) => s.pid === pid);
  return found && !values.chains[target]?.some((s) => s.source === found.value) ? found : undefined;
}

/** Makes the stand-in of `target` the first stage of its chain, so that a new
 *  stage goes on from it and its place can be changed. `has`: the car is known
 *  to have the PID, where only a stand-in for every case counted. */
export function adoptStandIn(values: OwnValues, target: string, has: boolean): OwnValues {
  const found = standInOf(values, target);
  if (!found) return values;
  const stage: ChainStage = { id: "stand-in", owner: "user", source: found.value, factor: 1, offset: 0, enabled: found.always || !has };
  return upsertChainStage({ ...values, standIns: values.standIns.filter((s) => s !== found) }, target, stage, "start");
}

/** Moves stage `id` up (-1) or down (+1) in `target`'s chain. */
export function moveChainStage(values: OwnValues, target: string, id: string, delta: -1 | 1): OwnValues {
  const list = values.chains[target];
  if (!list) return values;
  const idx = list.findIndex((s) => s.id === id);
  const to = idx + delta;
  if (idx < 0 || to < 0 || to >= list.length) return values;
  const next = [...list];
  [next[idx], next[to]] = [next[to], next[idx]];
  return { ...values, chains: { ...values.chains, [target]: next } };
}

/** Enables or disables a stage without removing it or changing its order. */
export function toggleChainStage(values: OwnValues, target: string, id: string, enabled: boolean): OwnValues {
  const list = values.chains[target];
  if (!list) return values;
  const next = list.map((s) => (s.id === id ? { ...s, enabled } : s));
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

