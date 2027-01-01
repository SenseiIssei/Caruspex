// The trips tab: what the trip computer kept of every drive.
import { carValue } from "../../state/carAccess";
import { savedTripTotals } from "../../state/garageTotals";
import type { ReactNode } from "react";
import type { GarageCar } from "../../api";
import { FindingRow, StatTile } from "../../components/Tiles";
import { translator } from "../../i18n";
import { amount, consumptionNumber, consumptionText, consumptionUnit, currencySign, distance as distanceText, money, moneyNumber, quantity, shownUnit, useUnits } from "../../lib/units";
import { shortDateTime } from "./shared";

const tr = translator("caruspex::GaragePage");

export function TripsTab({ car }: { car: GarageCar }) {
  useUnits();
  const totals = savedTripTotals(car);
  const rows: ReactNode[] = [];
  for (let i = carValue("Trips", car).length - 1; i >= 0; i--) {
    const trip = carValue("Trips", car)[i]!;
    let text = tr("%1, %2", distanceText(trip.distanceKm, 1), consumptionText(trip.averageL100));
    if (trip.cost > 0) text += tr(", %1", money(trip.cost));
    if (trip.maxSpeedKmh > 0) text += tr(", höchstens %1", quantity(trip.maxSpeedKmh, "km/h"));
    rows.push(
      <FindingRow
        key={`${trip.start}-${i}`}
        icon="route"
        tint="var(--accent)"
        title={shortDateTime(trip.start)}
        text={text}
        meta={trip.ecoScore >= 0 ? tr("Fahrstil %1", trip.ecoScore) : undefined}
      />,
    );
  }
  return (
    <div className="garage-tab">
      <div className="garage-tiles">
        <StatTile icon="route" caption={tr("Strecke gesamt")} value={amount(totals.distanceKm, "km")} unit={shownUnit("km")} />
        <StatTile icon="fuel" caption={tr("Verbrauch im Schnitt")} value={totals.economyKmPerL !== undefined ? consumptionNumber(100 / totals.economyKmPerL) : "--"} unit={consumptionUnit()} />
        <StatTile icon="file" caption={tr("Kosten gesamt")} value={totals.cost > 0 ? moneyNumber(totals.cost) : "--"} unit={currencySign()} />
      </div>
      <div className="garage-rows">
        {rows}
        {carValue("Trips", car).length === 0 ? (
          <FindingRow
            icon="route"
            tint="var(--info)"
            title={tr("Noch keine Fahrt gespeichert")}
            text={tr("Der Bordcomputer legt hier jede Fahrt ab, sobald sie zurückgesetzt oder die Verbindung getrennt wird.")}
          />
        ) : null}
      </div>
    </div>
  );
}
