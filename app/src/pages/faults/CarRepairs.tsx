// In the history of a car: what its faults were in the end.
import { carValue } from "../../state/carAccess";
import { useState } from "react";
import type { GarageCar, GarageRepair } from "../../api";
import { FindingRow } from "../../components/Tiles";
import { Button } from "../../components/ui";
import { translator } from "../../i18n";
import { carKey } from "../../state/garage";
import { forgetRepair } from "../../state/repairs";
import { shortDate } from "../garage/shared";
import { partName, ShareButton, ShareRepair, useRepairParts } from "./RepairAnswer";

const tr = translator("caruspex::Repairs");

export default function CarRepairs({ car }: { car: GarageCar }) {
  const parts = useRepairParts("", "");
  const [sharing, setSharing] = useState<GarageRepair | null>(null);
  if (!parts) return null;
  const id = carKey(car);
  return (
    <div className="garage-rows">
      {[...(carValue("Repairs", car) ?? [])].reverse().map((r) => (
        <FindingRow
          key={r.when + r.code}
          icon={r.back ? "alert" : "wrench"}
          tint={r.back ? "var(--warn)" : r.holds ? "var(--good)" : "var(--info)"}
          title={`${r.code}: ${partName(parts, r.part)}`}
          text={[r.back ? tr("Der Code kam am %1 zurück.", shortDate(r.back)) : "", r.note ?? ""].filter(Boolean).join(" ")}
          meta={
            <span className="row">
              {shortDate(r.when)}
              <ShareButton repair={r} onClick={() => setSharing(r)} />
              <Button small variant="ghost" icon="trash" title={tr("Antwort löschen")} onClick={() => forgetRepair(id, r)} />
            </span>
          }
        />
      ))}
      {sharing ? <ShareRepair carId={id} repair={sharing} parts={parts} onClose={() => setSharing(null)} /> : null}
    </div>
  );
}
