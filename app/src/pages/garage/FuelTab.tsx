// The fuel log tab.
import { carValue } from "../../state/carAccess";
import { fuelLogCost } from "../../state/garageTotals";
import { useState, type ReactNode } from "react";
import type { GarageCar } from "../../api";
import { FindingRow, StatTile } from "../../components/Tiles";
import { Button } from "../../components/ui";
import { translator } from "../../i18n";
import { consumptionNumber, consumptionUnit, currencySign, distance, money, moneyNumber, priceText, quantity, useUnits } from "../../lib/units";
import { carKey, fuelLogConsumption, removeFuel } from "../../state/garage";
import { FuelDialog } from "./dialogs";
import { shortDate } from "./shared";

const tr = translator("caruspex::GaragePage");

export function FuelTab({ car, odometer }: { car: GarageCar; odometer: number }) {
  // The car the dialog was opened for: another one may be picked behind it,
  // when a lost connection comes back.
  const [adding, setAdding] = useState<string | null>(null);
  useUnits();
  const total = fuelLogCost(car);
  const rows: ReactNode[] = [];
  for (let i = carValue("FuelLog", car).length - 1; i >= 0; i--) {
    const f = carValue("FuelLog", car)[i]!;
    const price = f.litres * f.pricePerLitre;
    let text = f.pricePerLitre > 0 ? tr("%1 zu %2", quantity(f.litres, "l", 2), priceText(f.pricePerLitre)) : quantity(f.litres, "l", 2);
    if (f.odometerKm >= 0) text += tr(", bei %1", distance(f.odometerKm));
    if (!f.full) text += tr(", nicht voll getankt");
    const index = i;
    rows.push(
      <div key={`${f.date}-${f.odometerKm}-${i}`} className="garage-line fade-in">
        <div className="grow">
          <FindingRow icon="fuel" tint="var(--accent)" title={shortDate(f.date)} text={text} meta={price > 0 ? money(price) : undefined} />
        </div>
        <Button variant="ghost" small icon="trash" title={tr("Entfernen")} onClick={() => removeFuel(carKey(car), index)} />
      </div>,
    );
  }
  const consumption = fuelLogConsumption(car);
  return (
    <div className="garage-tab">
      <div className="garage-tiles">
        <StatTile
          icon="fuel"
          caption={tr("Verbrauch laut Tankbuch")}
          value={consumptionNumber(consumption)}
          unit={consumptionUnit()}
          note={consumption > 0 ? undefined : tr("braucht zwei volle Tankfüllungen")}
        />
        <StatTile icon="file" caption={tr("Getankt gesamt")} value={total > 0 ? moneyNumber(total) : "--"} unit={currencySign()} />
        <div className="garage-tiles-action">
          <Button icon="fuel" onClick={() => setAdding(carKey(car))}>
            {tr("Tankfüllung eintragen")}
          </Button>
        </div>
      </div>
      <div className="garage-rows">
        {rows}
        {carValue("FuelLog", car).length === 0 ? (
          <FindingRow
            icon="fuel"
            tint="var(--info)"
            title={tr("Noch nichts eingetragen")}
            text={tr("Mit zwei vollen Tankfüllungen samt Kilometerstand rechnet Caruspex den echten Verbrauch aus.")}
          />
        ) : null}
      </div>
      {adding !== null ? <FuelDialog vin={adding} odometer={odometer} onClose={() => setAdding(null)} /> : null}
    </div>
  );
}
