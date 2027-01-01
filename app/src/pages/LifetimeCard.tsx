// "Since the car was new" on the trip computer: what the car has counted
// itself. One button reads it, nothing is asked before.
import { useState } from "react";
import { call } from "../api";
import { StatTile } from "../components/Tiles";
import { Button, Card } from "../components/ui";
import { localeNumber, translator } from "../i18n";
import { useBackendEvent } from "../lib/hooks";
import { useStore } from "../lib/store";
import { amount, consumptionNumber, consumptionText, consumptionUnit, quantity, shownUnit, toShown, useUnits } from "../lib/units";
import { lifetimeNeedsNote, lifetimeStore, lifetimeTitle, lifetimeUnconfirmed } from "../state/lifetime";
import { useSession } from "../state/session";

const tr = translator("caruspex::Lifetime");

export function LifetimeCard() {
  const connected = useSession((s) => s.connected);
  useUnits();
  const { row, asked } = useStore(lifetimeStore, (s) => s);
  const [reading, setReading] = useState(false);

  useBackendEvent("lifetime", ({ row: read }) => {
    setReading(false);
    lifetimeStore.set({ row: read, asked: true });
  });
  // Another car, or the same one after a break: only the latter keeps them.
  useBackendEvent("connected", ({ again }) => {
    if (!again) lifetimeStore.set({ row: null, asked: false });
  });
  useBackendEvent("car_switched", () => setReading(false));
  useBackendEvent("closed", () => setReading(false));

  const read = () => {
    setReading(true);
    void call("read_lifetime");
  };

  return (
    <Card
      icon="car"
      title={lifetimeTitle()}
      actions={
        <Button icon="refresh" disabled={!connected || reading} onClick={read}>
          {tr("Auslesen")}
        </Button>
      }
    >
      {row ? (
        <>
          <div className="trip-tiles">
            <StatTile icon="route" caption={tr("Strecke")} value={row.distanceKm >= 0 ? amount(row.distanceKm, "km") : undefined} unit={shownUnit("km")} />
            <StatTile
              icon="fuel"
              caption={tr("Verbrauch im Schnitt")}
              value={row.consumption >= 0 ? consumptionNumber(row.consumption) : undefined}
              unit={consumptionUnit()}
              note={row.recentConsumption >= 0 ? tr("zuletzt %1", consumptionText(row.recentConsumption)) : undefined}
            />
            <StatTile icon="fuel" caption={tr("Kraftstoff")} value={row.fuelLitres >= 0 ? localeNumber(toShown(row.fuelLitres, "l")) : undefined} unit={shownUnit("l")} />
            <StatTile
              icon="clock"
              caption={tr("Motorlaufzeit")}
              value={row.engineHours >= 0 ? localeNumber(row.engineHours) : undefined}
              unit="h"
              note={row.averageSpeed >= 0 ? tr("im Schnitt %1", quantity(row.averageSpeed, "km/h")) : undefined}
            />
          </div>
          {lifetimeNeedsNote(row) ? <div className="hint trip-lifetime-note">{lifetimeUnconfirmed()}</div> : null}
        </>
      ) : (
        <div className="subtle">
          {asked
            ? tr("Dieses Auto gibt keine Werte seit Neuwagen heraus.")
            : tr("Neue Autos mit Verbrennungsmotor oder Plug-in-Hybrid müssen in der EU seit 2021 Strecke und Kraftstoff über ihr ganzes Leben zählen und frei herausgeben.")}
        </div>
      )}
    </Card>
  );
}
