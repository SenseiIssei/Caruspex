// Operations of the Garage chain editor. Only the editor loads this module.
import type { ChainStage, OwnValues } from "./ownValues";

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

