// "Was soll ich jetzt tun?": what the session knows about the car goes to
// the backend (crate caruspex-advice), the list in three steps comes back.
// Used by the page of its own and by the card on the start page.
import { useEffect, useRef, useState } from "react";
import { call } from "../api";
import type { AdviceInput, AdviceReport } from "../api";
import { usePageActive } from "../lib/hooks";
import { live, readiness, session, useSession } from "./session";
import { allFaults, useAllFaults } from "./allFaults";

// What the driver sees on the dashboard; OBD cannot tell.
export interface Observations {
  milFlashing: boolean;
  redWarningLamp: boolean;
}

export const NO_OBSERVATIONS: Observations = { milFlashing: false, redWarningLamp: false };

// Coolant, engine speed and voltage: the values the rules look at.
const LIVE_PIDS = [0x05, 0x0c, 0x42];

export function adviceInput(observations: Observations): AdviceInput {
  const s = session.get();
  return {
    brand: s.identity?.codeBrand ?? "",
    faultsRead: s.haveFaults,
    faults: allFaults(s).map((f) => ({
      code: f.code,
      kind: f.kind,
      stored: f.stored,
      pending: !f.stored && !f.permanent,
      ecu: f.ecu,
      text: f.text,
    })),
    milOn: s.status ? s.status.mil : null,
    readiness: readiness(s.status),
    findings: s.healthFindings.map((f) => ({ id: f.id, level: f.level, title: f.title, explanation: f.explanation })),
    live: LIVE_PIDS.filter((pid) => live.has(pid)).map((pid) => ({ pid, value: live.get(pid)!.value })),
    ...observations,
  };
}

// The list for the car, recomputed when something about it changes and,
// while connected and on screen, every few seconds for the live values.
export function useAdvice(observations: Observations = NO_OBSERVATIONS): AdviceReport | null {
  const active = usePageActive();
  const connected = useSession((s) => s.connected);
  const faults = useAllFaults();
  const haveFaults = useSession((s) => s.haveFaults);
  const status = useSession((s) => s.status);
  const findings = useSession((s) => s.healthFindings);
  const identity = useSession((s) => s.identity);
  const [report, setReport] = useState<AdviceReport | null>(null);
  const [tick, setTick] = useState(0);

  // A hidden page does not ask; it asks again when it is shown, as the live
  // values may have moved meanwhile.
  const shownBefore = useRef(active);
  useEffect(() => {
    if (!active) shownBefore.current = false;
    if (!connected || !active) return;
    if (!shownBefore.current) setTick((n) => n + 1);
    shownBefore.current = true;
    const timer = setInterval(() => setTick((n) => n + 1), 4000);
    return () => clearInterval(timer);
  }, [connected, active]);
  // The same answer again does not draw the page again.
  const lastJson = useRef("");

  const { milFlashing, redWarningLamp } = observations;
  useEffect(() => {
    let cancelled = false;
    void call("what_to_do", { input: adviceInput({ milFlashing, redWarningLamp }) })
      .then((r) => {
        if (cancelled || !r) return;
        const json = JSON.stringify(r);
        if (json === lastJson.current) return;
        lastJson.current = json;
        setReport(r);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [connected, faults, haveFaults, status, findings, identity, milFlashing, redWarningLamp, tick]);

  return report;
}

// The note for the workshop: every point with what to tell them.
export function workshopNote(report: AdviceReport, heading: string): string {
  const lines = [heading, ""];
  for (const item of report.items) lines.push(`- ${item.workshop}`);
  return lines.join("\n");
}
