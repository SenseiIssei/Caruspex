// "Was soll ich jetzt tun?": what the session knows about the car goes to
// the backend (crate caruspex-advice), the list in three steps comes back.
// Used by the page of its own and by the card on the start page.
import { useEffect, useMemo, useRef, useState } from "react";
import { call } from "../api";
import type { AdviceInput, AdviceReport, FaultRow, Urgency } from "../api";
import { t, translator } from "../i18n";
import { useCarSwitch, usePageActive } from "../lib/hooks";
import { codeForHelp } from "../lib/faultHelp";
import { isVagNumber, unreadText, unreadUnits } from "../lib/unitFaults";
import { live, readiness, session, useSession } from "./session";
import { allFaults, useAllFaults } from "./allFaults";

// What the driver sees on the dashboard; OBD cannot tell.
export interface Observations {
  milFlashing: boolean;
  redWarningLamp: boolean;
}

export const NO_OBSERVATIONS: Observations = { milFlashing: false, redWarningLamp: false };

// Noticed once, not confirmed by the control unit yet.
export function isPending(f: Pick<FaultRow, "stored" | "permanent">): boolean {
  return !f.stored && !f.permanent;
}

/** Seen once and still being checked. A J1939 fault of a truck that is not
 *  active was active before, that is something else. */
export function isUnconfirmed(f: Pick<FaultRow, "code" | "stored" | "permanent">): boolean {
  return isPending(f) && !f.code.startsWith("SPN");
}

// How urgent a fault is, in the three steps of "what to do" (fault_urgency
// in crates/caruspex-advice; advice.test.ts holds the two together), so a
// fault has the same urgency on every page. A flashing lamp only the driver
// sees, that stays with the page that asks for it.
export function faultUrgency(severity: number, f: Pick<FaultRow, "stored" | "permanent">): Urgency {
  if (severity >= 4) return 0;
  if (severity === 3 || (severity === 2 && !isPending(f))) return 1;
  return 2;
}

// Coolant, engine speed and voltage: the values the rules look at.
const LIVE_PIDS = [0x05, 0x0c, 0x42];

export function adviceInput(observations: Observations): AdviceInput {
  const s = session.get();
  return {
    brand: s.identity?.codeBrand ?? "",
    faultsRead: s.haveFaults,
    faults: allFaults(s).map((f) => ({
      // With the failure type, so that the fault is called the same as in the
      // fault memory. A Volkswagen number stays short: pages find it by that.
      code: isVagNumber(f.code) ? f.code : codeForHelp(f),
      kind: f.kind,
      stored: f.stored,
      pending: isPending(f),
      ecu: f.ecu,
      text: f.text,
      ...(f.unit ? { unit: f.unit } : {}),
    })),
    milOn: s.status ? s.status.mil : null,
    readiness: readiness(s.status),
    findings: s.healthFindings.map((f) => ({ id: f.id, level: f.level, title: f.title, explanation: f.explanation })),
    live: LIVE_PIDS.filter((pid) => live.has(pid) && !live.get(pid)!.text).map((pid) => ({ pid, value: live.get(pid)!.value })),
    ...observations,
  };
}

// "All good" must not speak for a unit that kept its fault memory to itself.
export function withUnread(report: AdviceReport, faultsRead: boolean, unread: string): AdviceReport {
  if (!unread || !faultsRead || report.nothingRead || report.items.length > 0) return report;
  return { ...report, headline: t("caruspex::EcuPage", "Kein Fehler gespeichert"), summary: unread };
}

const tw = translator("caruspex::WhatToDoPage");

// With a car connected "connect and check the car" is the wrong advice: it is
// being read right now, or it kept its fault memory to itself.
export function withCar(report: AdviceReport, connected: boolean, reading: boolean): AdviceReport {
  if (!connected || !report.nothingRead) return report;
  return reading
    ? { ...report, headline: tw("Das Auto wird gerade gelesen"), summary: tw("Einen Moment, gleich steht hier, was zu tun ist.") }
    : { ...report, headline: tw("Fehlerspeicher noch nicht gelesen"), summary: tw("Ob Fehler gespeichert sind, ist noch offen. Lies das Auto noch einmal aus, mit eingeschalteter Zündung.") };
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
  const unread = useSession((s) => unreadText(unreadUnits(s.udsEcus)));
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
  const adviceCar = useRef(0);
  useCarSwitch(() => {
    adviceCar.current++;
    lastJson.current = "";
    setReport(null);
  });

  const { milFlashing, redWarningLamp } = observations;
  useEffect(() => {
    let cancelled = false;
    const mine = adviceCar.current;
    void call("what_to_do", { input: adviceInput({ milFlashing, redWarningLamp }) })
      .then((answer) => {
        if (cancelled || mine !== adviceCar.current || !answer) return;
        const r = withUnread(answer, haveFaults, unread);
        const json = JSON.stringify(r);
        if (json === lastJson.current) return;
        lastJson.current = json;
        setReport(r);
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [connected, faults, haveFaults, status, findings, identity, unread, milFlashing, redWarningLamp, tick]);

  const reading = useSession((s) => s.busy && !s.haveFaults);
  return useMemo(() => report && withCar(report, connected, reading), [report, connected, reading]);
}

// The note for the workshop: every point with what to tell them.
export function workshopNote(report: AdviceReport, heading: string): string {
  const lines = [heading, ""];
  for (const item of report.items) lines.push(`- ${item.workshop}`);
  return lines.join("\n");
}
