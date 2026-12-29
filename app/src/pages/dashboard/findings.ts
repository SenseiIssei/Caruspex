// The lines of the findings list on the start page, and what the health
// check shares with it.
import type { IconName } from "../../components/Icon";
import { t } from "../../i18n";
import type { HealthFindingRow, Urgency } from "../../api";
import type { DashboardFinding } from "../../state/session";
import { tierTitle } from "../WhatToDoPage";

const HP = "caruspex::HealthPage";

const TONE_COLOR: Record<DashboardFinding["tone"], string> = {
  bad: "var(--bad)",
  warn: "var(--warn)",
  good: "var(--good)",
  info: "var(--info)",
};

// One line of the findings list, with the exact tint (a critical code has
// its own red) next to the tone the report uses.
export interface ShownFinding extends DashboardFinding {
  tint: string;
}

export interface Shown {
  score: number;
  caption: string;
  subcaption: string;
  findings: ShownFinding[];
  clickableFaults: boolean;
}

// Icon, tone and word for an analysis level (0 good .. 3 critical).
export function levelIcon(level: number): IconName {
  return level === 0 ? "check-circle" : level === 1 ? "info" : level === 2 ? "alert" : "x-circle";
}
export function levelTone(level: number): DashboardFinding["tone"] {
  return level === 0 ? "good" : level === 1 ? "info" : level === 2 ? "warn" : "bad";
}
export function levelLabel(level: number): string {
  return level === 0 ? t(HP, "In Ordnung") : level === 1 ? t(HP, "Hinweis") : level === 2 ? t(HP, "Bald ansehen") : t(HP, "Dringend");
}

export const levelColour = (level: number): string => TONE_COLOR[levelTone(level)];

// The step of a health check finding. A fault code has the same words here
// as in the fault memory and in "what to do".
export function stepLabel(f: Pick<HealthFindingRow, "id" | "level">): string {
  return f.id.startsWith("fault:") ? tierTitle((3 - f.level) as Urgency) : levelLabel(f.level);
}

export function finding(icon: string, tone: DashboardFinding["tone"], title: string, text: string, meta = "", tint?: string): ShownFinding {
  return { icon, tone, title, text, meta, tint: tint ?? TONE_COLOR[tone] };
}

/** By urgency, and within the same one by how severe the fault is. */
export function mostUrgentFirst<T>(list: readonly T[], levels: readonly number[], severities: readonly number[]): T[] {
  const more = (of: readonly number[], a: number, b: number) => (of[b] ?? 0) - (of[a] ?? 0);
  return list
    .map((_, i) => i)
    .sort((a, b) => more(levels, a, b) || more(severities, a, b))
    .map((i) => list[i]!);
}
