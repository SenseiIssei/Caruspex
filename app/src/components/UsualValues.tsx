// "As usual?": the values of the health check just finished against what this
// very car had in its first checks.
import { useMemo } from "react";
import type { UsualRow } from "../api";
import { translator } from "../i18n";
import { quantity, useUnits } from "../lib/units";
import { carValue } from "../state/carAccess";
import { findCar, useGarage } from "../state/garage";
import { useSession } from "../state/session";
import { compareUsual } from "../state/usualValues";
import { FindingRow } from "./Tiles";
import { Card } from "./ui";

const tr = translator("caruspex::UsualValues");

const digits = (unit: string) => (unit === "1/min" ? 0 : 1);

export function UsualValues({ rows }: { rows: UsualRow[] }) {
  useUnits();
  const carId = useSession((s) => s.carId || s.vin);
  const kept = useGarage(() => carValue("Usual", findCar(carId)));
  const values = useMemo(() => compareUsual(kept, rows), [kept, rows]);
  if (!kept || values.length === 0) return null;
  const known = values.filter((v) => v.usual !== undefined);
  const odd = known.some((v) => v.different);
  return (
    <Card icon="activity" title={tr("Wie sonst?")}>
      <div className="subtle">
        {known.length === 0
          ? tr("Caruspex merkt sich die Werte dieses Autos bei warmem Motor im Leerlauf. Ab dem vierten Check steht hier, ob etwas anders ist als sonst.")
          : odd
            ? tr("Etwas ist anders als bei den ersten Checks dieses Autos. Das ist noch kein Fehler, kann aber ein frühes Zeichen von Verschleiß sein. Klimaanlage und Licht ausschalten und noch einmal prüfen.")
            : tr("Bei warmem Motor im Leerlauf ist alles wie bei den ersten Checks dieses Autos.")}
      </div>
      {known.map((v) => (
        <FindingRow
          key={v.pid}
          icon={v.different ? "alert" : "check-circle"}
          tint={v.different ? "var(--warn)" : "var(--good)"}
          title={v.name}
          text={tr("Jetzt %1, sonst %2", quantity(v.value, v.unit, digits(v.unit), v.name), quantity(v.usual!, v.unit, digits(v.unit), v.name))}
        />
      ))}
    </Card>
  );
}
