// "Does the repair hold?" on the fault page: what became of the codes of the
// last clearing. Only reads. Shows nothing for a car without a clearing.
import { carValue } from "../../state/carAccess";
import { useEffect, useState } from "react";
import { call, type RepairCheckRow } from "../../api";
import { Button, Card, Pill } from "../../components/ui";
import { localeNumber, translator } from "../../i18n";
import { useBackendEvent } from "../../lib/hooks";
import { distance, useUnits } from "../../lib/units";
import { forgetCleared, noteHolds, repairRows, type RepairRow, type RepairState } from "../../state/repairs";
import { findCar, useGarage } from "../../state/garage";
import { useSession } from "../../state/session";
import { shortDate } from "../garage/shared";
import { RepairAnswer } from "./RepairAnswer";
import "./RepairHoldsCard.css";

const tr = translator("caruspex::RepairHolds");

const TONE: Record<RepairState, string> = {
  back: "var(--bad)",
  permanent: "var(--warn)",
  open: "var(--info)",
  early: "var(--info)",
  unknown: "var(--info)",
  holds: "var(--good)",
};

function caption(state: RepairState): string {
  switch (state) {
    case "back":
      return tr("Wieder da");
    case "permanent":
      return tr("Noch nicht bestätigt");
    case "open":
      return tr("Noch nicht geprüft");
    case "early":
    case "unknown":
      return tr("Bisher nicht zurück");
    case "holds":
      return tr("Sieht gut aus");
  }
}

function explain(row: RepairRow, warmUps: number | null): string {
  switch (row.state) {
    case "back":
      return tr("Seit %1 wieder im Fehlerspeicher. Die Ursache ist vermutlich noch da.", shortDate(row.back ?? ""));
    case "permanent":
      return tr("Das Auto führt den Fehler noch als dauerhaften Eintrag. Es löscht ihn selbst, sobald seine eigene Prüfung oft genug bestanden ist.");
    case "open":
      return tr("Das Auto hat den Selbsttest dafür seit dem Löschen noch nicht abgeschlossen: %1.", row.test ?? "");
    case "early":
      return tr("Dieser Fehler wird beim Fahren ständig überwacht. Nach drei Fahrten, auf denen der Motor warm wird, lässt sich mehr sagen, bisher sind es %1.", localeNumber(warmUps ?? 0));
    case "unknown":
      return tr("Dieser Fehler wird beim Fahren ständig überwacht. Das Auto verrät nicht, wie viel seit dem Löschen gefahren wurde.");
    case "holds":
      return row.test
        ? tr("Der Selbsttest dafür ist gelaufen und hat nichts gefunden: %1.", row.test)
        : tr("Seit dem Löschen wurde der Motor %1-mal warm, ohne dass der Fehler zurückkam.", localeNumber(warmUps ?? 0));
  }
}

export default function RepairHoldsCard() {
  useUnits();
  const connected = useSession((s) => s.connected);
  const carId = useSession((s) => s.carId || s.vin);
  const faults = useSession((s) => (s.haveFaults ? s.faults : null));
  const status = useSession((s) => s.status);
  const cleared = useGarage(() => carValue("ClearedFaults", findCar(carId)));
  const when = cleared?.when;
  // An answer only counts for the clearing it was asked for.
  const [answer, setAnswer] = useState<{ when?: string; row: RepairCheckRow } | null>(null);

  useBackendEvent("repair_check", ({ row }) => setAnswer({ when, row }));

  // Asked anew after every read of the fault memory; a clearing changes both
  // at almost the same time and is worth one question.
  useEffect(() => {
    if (!connected || !when) return;
    const timer = setTimeout(() => {
      const codes = carValue("ClearedFaults", findCar(carId))?.codes.map((c) => c.code);
      if (codes) void call("check_repairs", { codes });
    }, 300);
    return () => clearTimeout(timer);
  }, [connected, carId, when, status]);

  const check = connected && cleared && answer?.when === when ? answer?.row : undefined;
  const rows = cleared && check ? repairRows(cleared, faults, check) : [];
  const holding = rows.filter((r) => r.state === "holds").map((r) => r.code).join(" ");
  useEffect(() => {
    if (holding) noteHolds(carId, holding.split(" "));
  }, [carId, holding]);

  if (!cleared || !check || rows.length === 0) return null;
  const since = shortDate(cleared.when);
  return (
    <Card
      icon="shield"
      title={tr("Hält die Reparatur?")}
      actions={
        <Button onClick={() => forgetCleared(carId)} title={tr("Vergisst die gelöschten Fehler. Am Auto ändert sich nichts.")}>
          {tr("Nicht mehr verfolgen")}
        </Button>
      }
    >
      <div className="subtle">
        {check.distanceKm === null
          ? tr("Gelöscht am %1.", since)
          : tr("Gelöscht am %1, seitdem %2 gefahren.", since, distance(check.distanceKm))}
      </div>
      <ul className="repair-list">
        {rows.map((row) => (
          <li key={row.code}>
            <div className="repair-head">
              <span className="ltr repair-code">{row.code}</span>
              <span className="grow">{row.text}</span>
              <Pill tone={TONE[row.state]}>{caption(row.state)}</Pill>
            </div>
            <div className="subtle">{explain(row, check.warmUps)}</div>
            {row.state === "back" ? null : <RepairAnswer carId={carId} code={row.code} text={row.text} sure={row.state === "holds"} />}
          </li>
        ))}
      </ul>
    </Card>
  );
}
