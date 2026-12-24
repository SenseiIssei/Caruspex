// The rating of the start page: the score ring and the findings beside it.
import { useEffect, useRef, useState } from "react";
import type { HealthFindingRow, Level } from "../../api";
import { translator } from "../../i18n";
import { useAppEvent, useBackendEvent } from "../../lib/hooks";
import { gradeCaption, rate } from "../../lib/rating";
import { recordCheck, session, type SessionState } from "../../state/session";
import { faultUrgency } from "../../state/advice";
import { describeFault, severityColor, severityTone } from "../FaultsPage";
import { tierTitle } from "../WhatToDoPage";
import { finding, levelIcon, levelTone, stepLabel, type Shown, type ShownFinding } from "./findings";

const tr = translator("caruspex::DashboardPage");

export function useHealthRating({
  connected,
  haveRead,
  faults,
  status,
  brand,
}: {
  connected: boolean;
  haveRead: boolean;
  faults: SessionState["faults"];
  status: SessionState["status"];
  brand: string;
}): Shown {
  // The result of a full health check replaces the page's own rating until
  // the connection closes.
  const [external, setExternal] = useState<Shown | null>(null);
  const [shown, setShown] = useState<Shown>({ score: -1, caption: "", subcaption: "", findings: [], clickableFaults: false });

  // showFindings(): what the ring and the list show, and what the report and
  // the garage get from the start page.
  const show = (next: Shown) => {
    setShown(next);
    session.set({
      score: next.score,
      scoreCaption: next.caption,
      findings: next.findings.map(({ icon, tone, title, text, meta }) => ({ icon, tone, title, text, meta })),
    });
    if (next.score >= 0) recordCheck();
  };
  const showRef = useRef(show);
  showRef.current = show;

  useAppEvent<{ score: number; caption: string; findings: HealthFindingRow[] }>("dashboard:health", ({ score, caption, findings }) => {
    setExternal({
      score,
      caption,
      subcaption: tr("Gesundheit"),
      findings: findings.map((f) =>
        finding(levelIcon(f.level), levelTone(f.level), f.title, `${stepLabel(f)} · ${f.advice || f.explanation}`),
      ),
      clickableFaults: false,
    });
  });

  useBackendEvent("closed", () => setExternal(null));

  // rebuildFindings(): a simple rating until the full health check reports.
  useEffect(() => {
    if (external) {
      showRef.current(external);
      return;
    }
    if (!connected) {
      showRef.current({
        score: -1,
        caption: tr("Noch offen"),
        subcaption: tr("Gesundheit"),
        findings: [
          finding("info", "info", tr("Noch nichts geprüft"), tr("Nach dem Verbinden steht hier, was mit dem Auto los ist, in einfachen Worten.")),
        ],
        clickableFaults: false,
      });
      return;
    }
    if (!haveRead) {
      showRef.current({
        score: -1,
        caption: tr("Bereit"),
        subcaption: tr("Noch nicht gelesen"),
        findings: [
          finding(
            "sparkles",
            "info",
            tr("Bereit zur Prüfung"),
            tr("Der Knopf oben liest Fahrzeugdaten, Fehlerspeicher, Bereitschaftstests und Steuergeräte."),
            "",
            "var(--accent)",
          ),
        ],
        clickableFaults: false,
      });
      return;
    }

    let cancelled = false;
    void Promise.all(faults.map((f) => describeFault(f.code, brand))).then((described) => {
      if (cancelled) return;
      // Faults, lamp and open readiness tests count as much as in the health
      // check, which only looks at more.
      const levels: Level[] = [];
      const list: ShownFinding[] = [];
      faults.forEach((f, i) => {
        const { info, where } = described[i]!;
        const urgency = faultUrgency(info.severity, f);
        levels.push((3 - urgency) as Level);
        list.push(
          finding(
            "alert",
            severityTone(info.severity),
            `${f.code}  ${info.known ? info.text : f.text}`,
            `${tierTitle(urgency)} · ${f.kind} · ${where.name}`,
            "",
            severityColor(info.severity),
          ),
        );
      });
      const mil = status?.mil ?? false;
      const incomplete = status ? status.monitorReady.filter((ready) => !ready).length : 0;
      if (status && mil) {
        levels.push(2);
        list.push(
          finding(
            "engine",
            "bad",
            tr("Motorkontrollleuchte an"),
            tr("Das Steuergerät meldet einen abgasrelevanten Fehler. Bald in die Werkstatt oder selbst nachsehen."),
          ),
        );
      }
      if (status && incomplete > 0) {
        levels.push(1);
        list.push(
          finding(
            "clock",
            "info",
            incomplete === 1 ? tr("1 Bereitschaftstest noch offen") : tr("%1 Bereitschaftstests noch offen", incomplete),
            tr("Nach dem Löschen oder einem Batteriewechsel normal. Für die AU sollten sie abgeschlossen sein."),
          ),
        );
      }
      if (list.length === 0) {
        // Without an answer about the lamp nothing is said about it.
        const text = status ? tr("Kein Fehler gespeichert, die Lampe ist aus.") : tr("Kein Fehler gespeichert.");
        list.push(finding("check-circle", "good", tr("Alles in Ordnung"), text));
      }
      const { score, grade } = rate(levels);
      // The most urgent first; without a finding there is only the good line.
      const order = list.map((_, i) => i).sort((a, b) => (levels[b] ?? 0) - (levels[a] ?? 0));
      showRef.current({ score, caption: gradeCaption(grade), subcaption: tr("Gesundheit"), findings: order.map((i) => list[i]!), clickableFaults: true });
    });
    return () => {
      cancelled = true;
    };
  }, [external, connected, haveRead, faults, status, brand]);

  return shown;
}
