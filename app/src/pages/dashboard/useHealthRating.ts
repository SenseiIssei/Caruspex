// The rating of the start page: the score ring and the findings beside it.
import { useEffect, useRef, useState } from "react";
import type { HealthFindingRow, Level } from "../../api";
import { t, translator } from "../../i18n";
import { useAppEvent, useBackendEvent, useCarSwitch } from "../../lib/hooks";
import { gradeCaption, rate } from "../../lib/rating";
import { unreadText, unreadUnits } from "../../lib/unitFaults";
import { codesOf, recordCheck, session, useSession, type SessionState } from "../../state/session";
import { faultUrgency } from "../../state/advice";
import { codeForHelp, faultHelp } from "../../lib/faultHelp";
import { severityColor, severityTone } from "../FaultsPage";
import { tierTitle } from "./tiers";
import { finding, levelIcon, levelTone, mostUrgentFirst, stepLabel, type Shown, type ShownFinding } from "./findings";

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
  // Units that did not hand out their fault memory: the good line must not
  // speak for them.
  const unread = useSession((s) => unreadText(unreadUnits(s.udsEcus)));
  // The result of a full health check replaces the page's own rating until
  // the connection closes or the fault memory holds other codes: cleared, or
  // a new one came up while driving.
  const [external, setExternal] = useState<(Shown & { codes: string }) | null>(null);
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
      codes: codesOf(session.get().faults),
    });
  });

  useBackendEvent("closed", () => setExternal(null));
  useCarSwitch(() => {
    cleared.current = false;
    setExternal(null);
  });
  const codes = codesOf(faults);
  const checked = external && external.codes === codes ? external : null;
  useEffect(() => {
    if (external && external.codes !== codes) setExternal(null);
  }, [external, codes]);

  // After clearing, the last check names faults and a lamp that are gone. It
  // stays until the new list is here: rating the old one again would look
  // like the codes had come back.
  const cleared = useRef(false);
  useBackendEvent("memory_cleared", () => {
    cleared.current = true;
  });
  useBackendEvent("faults", () => {
    if (!cleared.current) return;
    cleared.current = false;
    setExternal(null);
  });

  // rebuildFindings(): a simple rating until the full health check reports.
  useEffect(() => {
    if (checked) {
      showRef.current(checked);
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
    void Promise.all(faults.map((f) => faultHelp(codeForHelp(f), brand, f.unit))).then((described) => {
      if (cancelled) return;
      // Faults, lamp and open readiness tests count as much as in the health
      // check, which only looks at more.
      const levels: Level[] = [];
      const severities: number[] = [];
      const list: ShownFinding[] = [];
      faults.forEach((f, i) => {
        const { info, where } = described[i]!;
        const urgency = faultUrgency(info.severity, f);
        levels.push((3 - urgency) as Level);
        severities.push(info.severity);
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
        list.push(
          unread
            ? finding("info", "info", t("caruspex::EcuPage", "Kein Fehler gespeichert"), unread)
            : finding("check-circle", "good", tr("Alles in Ordnung"), text),
        );
      }
      const { score, grade } = rate(levels);
      // The most urgent first; without a finding there is only the good line.
      const findings = mostUrgentFirst(list, levels, severities);
      showRef.current({ score, caption: gradeCaption(grade), subcaption: tr("Gesundheit"), findings, clickableFaults: true });
    });
    return () => {
      cancelled = true;
    };
  }, [checked, connected, haveRead, faults, status, brand, unread]);

  return shown;
}
