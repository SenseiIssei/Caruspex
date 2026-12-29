// At a fault: what this code was the last time on this car, and what it was
// on other cars whose owners told.
import { carValue } from "../../state/carAccess";
import { translator } from "../../i18n";
import { findCar, useGarage } from "../../state/garage";
import { useSession } from "../../state/session";
import { shortDate } from "../garage/shared";
import { partName, useRepairParts } from "./RepairAnswer";

const tr = translator("caruspex::Repairs");

export default function PastRepairs({ code }: { code: string }) {
  const carId = useSession((s) => s.carId || s.vin);
  const brand = useSession((s) => (s.identity?.known ? s.identity.brand : ""));
  const parts = useRepairParts(code, brand);
  const repairs = useGarage(() => carValue("Repairs", findCar(carId)));
  const mine = repairs?.filter((r) => r.code === code) ?? [];
  const shared = parts?.shared;
  if (!parts || (mine.length === 0 && !shared)) return null;
  return (
    <section className="faults-section">
      <div className="eyebrow">{tr("Was es am Ende war")}</div>
      {mine.map((r) => (
        <div key={r.when} className="faults-cause">
          {r.back
            ? tr("Bei deinem Auto am %1: %2. Der Code kam am %3 zurück.", shortDate(r.when), partName(parts, r.part), shortDate(r.back))
            : tr("Bei deinem Auto am %1: %2.", shortDate(r.when), partName(parts, r.part))}
          {r.note ? ` ${r.note}` : ""}
        </div>
      ))}
      {shared?.parts.slice(0, 3).map((p) => (
        <div key={p.id} className="faults-cause">
          {shared.sameBrand
            ? tr("Bei %1 von %2 Autos deiner Marke mit diesem Code: %3.", p.cars, shared.cars, partName(parts, p.id))
            : tr("Bei %1 von %2 Autos mit diesem Code: %3.", p.cars, shared.cars, partName(parts, p.id))}
        </div>
      ))}
      {shared ? <div className="hint">{tr("Von Leuten geteilt, die es repariert haben. Prüfe trotzdem, ob es bei dir passt.")}</div> : null}
    </section>
  );
}
