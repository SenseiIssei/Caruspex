// The rating of the car, the same on the start page and in the health check
// (rate() in crates/caruspex-analysis/src/common.rs). The worst finding
// decides the colour and its word, and each colour has its own range: green
// from 85, yellow 50 to 84, red up to 49.
import type { Level } from "../api/types";
import { t } from "../i18n";

const PENALTY = [0, 3, 12, 30] as const;
const RANGE = [
  [85, 100],
  [50, 84],
  [0, 49],
] as const;

export type Grade = 0 | 1 | 2;

export function rate(levels: readonly Level[]): { score: number; grade: Grade } {
  const worst = Math.max(0, ...levels);
  const grade: Grade = worst === 3 ? 2 : worst === 2 ? 1 : 0;
  const [low, high] = RANGE[grade];
  const left = levels.reduce<number>((sum, level) => sum - PENALTY[level], 100);
  return { score: Math.min(high, Math.max(low, left)), grade };
}

/** The grade a stored score belongs to. */
export function gradeOf(score: number): Grade {
  return score >= RANGE[0][0] ? 0 : score >= RANGE[1][0] ? 1 : 2;
}

export function gradeCaption(grade: Grade): string {
  const MW = "caruspex::MainWindow";
  return grade === 0 ? t(MW, "Gut in Schuss") : grade === 1 ? t(MW, "Braucht Pflege") : t(MW, "Bitte ansehen");
}
