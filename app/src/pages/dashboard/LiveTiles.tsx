// The four value tiles of the start page.
import { useState } from "react";
import type { LiveRow } from "../../api";
import { StatTile } from "../../components/Tiles";
import { localeNumber, translator } from "../../i18n";
import { useBackendEvent } from "../../lib/hooks";
import { amount, shownUnit, toShown, useUnits } from "../../lib/units";
import { perBattery } from "../../lib/voltage";
import { useLiveRows } from "../../state/liveView";

const tr = translator("caruspex::DashboardPage");

// Battery, coolant, odometer and tank. Kept in their own component so a live
// value redraws four tiles, not the whole page.
const TILE_PIDS = [0x42, 0x05, 0xa6, 0x2f];

export function LiveTiles() {
  useUnits();
  // A row with text has no number: a status, or the blank marker of a value
  // that is not there any more. Its 0 is never shown.
  const [toldRow, coolantRow, odometerRow, fuelRow] = useLiveRows(TILE_PIDS);
  const number = (row: LiveRow | undefined) => (row && !row.text ? row.value : undefined);
  const told = number(toldRow);
  const coolant = number(coolantRow);
  const odometer = number(odometerRow);
  const fuel = number(fuelRow);
  // Sent while the car itself does not tell its voltage.
  const [atSocket, setAtSocket] = useState<number>();
  useBackendEvent("adapter_voltage", ({ volts }) => setAtSocket(volts));
  useBackendEvent("closed", () => setAtSocket(undefined));
  const battery = told ?? atSocket;
  return (
    <div className="dash-tiles">
      <StatTile
        icon="battery"
        caption={tr("Batterie")}
        value={battery !== undefined ? localeNumber(battery, 1) : undefined}
        unit={battery !== undefined ? "V" : undefined}
        state={told === undefined ? undefined : perBattery(battery!) < 11.8 ? "var(--bad)" : perBattery(battery!) < 12.3 ? "var(--warn)" : "var(--good)"}
        scale={battery === undefined ? undefined : (perBattery(battery) - 10) / 5}
        note={told === undefined && atSocket !== undefined ? tr("am Adapter gemessen") : undefined}
      />
      <StatTile
        icon="thermometer"
        caption={tr("Kühlmittel")}
        value={coolant !== undefined ? localeNumber(toShown(coolant, "°C"), 0) : undefined}
        unit={coolant !== undefined ? shownUnit("°C") : undefined}
        state={coolant === undefined ? undefined : coolant > 110 ? "var(--bad)" : coolant < 70 ? "var(--info)" : "var(--good)"}
        scale={coolant === undefined ? undefined : coolant / 120}
        note={coolant !== undefined && coolant < 70 ? tr("noch nicht warm") : undefined}
      />
      <StatTile
        icon="route"
        caption={tr("Kilometerstand")}
        value={odometer !== undefined ? amount(odometer, "km") : undefined}
        unit={odometer !== undefined ? shownUnit("km") : undefined}
      />
      <StatTile
        icon="fuel"
        caption={tr("Tank")}
        value={fuel !== undefined ? localeNumber(fuel, 0) : undefined}
        unit={fuel !== undefined ? "%" : undefined}
        state={fuel === undefined ? undefined : fuel < 12 ? "var(--warn)" : "var(--good)"}
        scale={fuel === undefined ? undefined : fuel / 100}
      />
    </div>
  );
}
