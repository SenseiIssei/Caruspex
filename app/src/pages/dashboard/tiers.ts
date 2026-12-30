// The three steps of "Was tun?" as other pages name them. The dashboard needs
// them at start, the page itself loads when it is opened.
import type { AdviceReport, Urgency } from "../../api";
import { translator } from "../../i18n";

const tr = translator("caruspex::WhatToDoPage");

export const TIER_TONE: Record<Urgency, string> = { 0: "var(--bad)", 1: "var(--warn)", 2: "var(--good)" };

export function tierTitle(u: Urgency): string {
  return u === 0 ? tr("Sofort anhalten") : u === 1 ? tr("Bald in die Werkstatt") : tr("Kann warten");
}

// The tone of the whole list: its most urgent step.
export function reportTone(report: AdviceReport | null): string {
  if (!report || report.nothingRead) return "var(--accent)";
  const worst = report.items[0]?.urgency;
  return worst === undefined ? "var(--good)" : TIER_TONE[worst];
}
