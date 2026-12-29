// The service plan tab.
import { carValue } from "../../state/carAccess";
import { useState } from "react";
import { call } from "../../api";
import type { GarageCar, GarageService } from "../../api";
import type { IconName } from "../../components/Icon";
import { FindingRow } from "../../components/Tiles";
import { toast } from "../../components/Toast";
import { Button } from "../../components/ui";
import { translator } from "../../i18n";
import { serviceCalendar } from "../../lib/calendar";
import { distance, useUnits } from "../../lib/units";
import { carKey, isoDate, removeService, serviceStatus } from "../../state/garage";
import { DoneDialog, ServiceDialog } from "./dialogs";
import { shortDate } from "./shared";

const tr = translator("caruspex::GaragePage");

export function ServicesTab({ car, odometer }: { car: GarageCar; odometer: number }) {
  // With the car it was opened for: another one may be picked behind it, when
  // a lost connection comes back.
  const [dialog, setDialog] = useState<{ car: string } & ({ kind: "add" } | { kind: "edit" | "done"; service: GarageService }) | null>(null);
  useUnits();
  const statuses = serviceStatus(car, odometer);
  const dated = carValue("Services", car).some((s) => s.intervalMonths > 0 && s.lastDate);
  const saveCalendar = async () => {
    try {
      const path = await call("save_text_file", {
        title: tr("Termine speichern"),
        suggestedName: `caruspex-service-${isoDate()}.ics`,
        filters: [{ name: tr("Kalender (*.ics)"), extensions: ["ics"] }],
        content: serviceCalendar(car, carValue("Name", car) || carValue("Description", car)).text,
      });
      if (path) toast(tr("Termine gespeichert: %1. Öffne die Datei, um sie in deinen Kalender zu übernehmen.", path), "success");
    } catch {
      toast(tr("Speichern hat nicht geklappt."), "error");
    }
  };
  return (
    <div className="garage-tab">
      <div className="garage-bar">
        <span className="subtle grow">{tr("Was wann fällig ist, nach Kilometer oder Zeit, je nachdem was zuerst kommt.")}</span>
        {dated ? (
          <Button
            variant="ghost"
            icon="clock"
            title={tr("Speichert alle Wartungen mit Datum als Kalender-Datei, mit Erinnerung zwei Wochen vorher.")}
            onClick={() => void saveCalendar()}
          >
            {tr("Für den Kalender")}
          </Button>
        ) : null}
        <Button icon="wrench" onClick={() => setDialog({ car: carKey(car), kind: "add" })}>
          {tr("Wartung hinzufügen")}
        </Button>
      </div>
      <div className="garage-rows">
        {statuses.map((st) => {
          const s = st.service;
          let tint = "var(--text-faint)";
          let icon: IconName = "clock";
          if (st.state === "due") {
            tint = "var(--bad)";
            icon = "alert";
          } else if (st.state === "soon") {
            tint = "var(--warn)";
          } else if (st.state === "ok") {
            tint = "var(--good)";
            icon = "check-circle";
          }
          const rule: string[] = [];
          if (s.intervalKm > 0) rule.push(tr("alle %1", distance(s.intervalKm)));
          if (s.intervalMonths > 0) rule.push(tr.n("alle %n Monat(e)", s.intervalMonths));
          let text = rule.join(tr(" oder "));
          if (s.lastDate || s.lastKm >= 0) {
            const last: string[] = [];
            if (s.lastDate) last.push(shortDate(s.lastDate));
            if (s.lastKm >= 0) last.push(distance(s.lastKm));
            text += `\n${tr("Zuletzt: %1", last.join(", "))}`;
          }
          return (
            <div key={s.id} className="garage-line fade-in">
              <div className="grow">
                <FindingRow
                  icon={icon}
                  tint={tint}
                  title={s.title}
                  text={<span className="wrap">{text.trim()}</span>}
                  meta={st.text}
                  onClick={() => setDialog({ car: carKey(car), kind: "edit", service: s })}
                />
              </div>
              <Button variant="ghost" small icon="check" onClick={() => setDialog({ car: carKey(car), kind: "done", service: s })}>
                {tr("Erledigt")}
              </Button>
              <Button variant="ghost" small icon="trash" title={tr("Entfernen")} onClick={() => removeService(carKey(car), s.id)} />
            </div>
          );
        })}
        {carValue("Services", car).length === 0 ? (
          <FindingRow
            icon="wrench"
            tint="var(--info)"
            title={tr("Noch keine Wartung eingetragen")}
            text={tr("Ölwechsel, Inspektion, HU und mehr: einmal eintragen, Caruspex erinnert beim Verbinden.")}
          />
        ) : null}
      </div>
      {dialog?.kind === "add" ? <ServiceDialog vin={dialog.car} odometer={odometer} edit={null} onClose={() => setDialog(null)} /> : null}
      {dialog?.kind === "edit" ? <ServiceDialog vin={dialog.car} odometer={odometer} edit={dialog.service} onClose={() => setDialog(null)} /> : null}
      {dialog?.kind === "done" ? <DoneDialog vin={dialog.car} service={dialog.service} odometer={odometer} onClose={() => setDialog(null)} /> : null}
    </div>
  );
}
