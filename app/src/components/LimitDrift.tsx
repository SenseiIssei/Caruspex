// A word on component tests that come closer to their limit from one result
// to the next. Shows nothing for a car without any.
import { carValue } from "../state/carAccess";
import { useMemo } from "react";
import { translator } from "../i18n";
import { findCar, useGarage } from "../state/garage";
import { limitTrends } from "../state/limitHistory";
import { useSession } from "../state/session";
import { Note } from "./ui";

const tr = translator("caruspex::GaragePage");

export function LimitDrift() {
  const carId = useSession((s) => s.carId || s.vin);
  const limits = useGarage(() => carValue("Limits", findCar(carId)));
  const names = useMemo(
    () =>
      limitTrends(limits)
        .filter((x) => x.shrinking)
        .map((x) => [x.test.component, x.test.name].filter(Boolean).join(": ")),
    [limits],
  );
  if (names.length === 0) return null;
  return (
    <Note icon="alert" tone="var(--warn)" title={tr("Kommt der Grenze näher")}>
      {`${names.join("\n")}\n${tr("Noch bestanden, aber jedes Ergebnis liegt näher an der Grenze als das davor. Den Verlauf zeigt die Garage unter Bauteilprüfungen.")}`}
    </Note>
  );
}
