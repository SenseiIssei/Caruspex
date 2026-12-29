// The fuel level source of a car: search, choose, confirm and switch off.
import { carValue } from "../../state/carAccess";
import { call } from "../../api";
import type { GarageCar, GarageFuelSource } from "../../api";
import { translator } from "../../i18n";
import { generationOf } from "../../lib/vehicleIdentity";
import {
  chooseFuelHit,
  confirmFuelSource,
  failFuelSearch,
  needsTankSize,
  setFuelSource,
  setFuelSourceEnabled,
  startFuelSearch,
} from "../../state/fuelSourceState";
import { carKey, useGarage } from "../../state/garage";
import { session, useSession } from "../../state/session";

const tr = translator("caruspex::GaragePage");

async function carForFuel(car: GarageCar): Promise<{ brand: string; model: string; year: number; yearFrom: number; yearTo: number }> {
  const chosenModel = carValue("Model", car);
  const picked = chosenModel ? await generationOf(chosenModel).catch(() => null) : null;
  let brand = picked?.brand ?? "";
  let model = picked?.model ?? "";
  let year = 0;
  let yearFrom = picked?.yearFrom ?? 0;
  let yearTo = picked?.yearTo ?? 0;
  const identity = session.get().identity;
  if (!brand && identity?.generation) {
    brand = identity.generation.brand;
    model = identity.generation.model;
    yearFrom = identity.generation.yearFrom;
    yearTo = identity.generation.yearTo;
    year = identity.year ?? 0;
  }
  if (car.vin && car.vinSource !== "manual") {
    const match = await call("match_vin", { vin: car.vin }).catch(() => null);
    if (match) {
      if (!year && match.year > 0) year = match.year;
      if (!brand && match.brand) brand = match.brand;
      if (!model && match.generation) {
        brand = match.generation.brand;
        model = match.generation.model;
        yearFrom = match.generation.yearFrom;
        yearTo = match.generation.yearTo;
      }
    }
  }
  if (!year && yearFrom > 0 && yearFrom === yearTo) year = yearFrom;
  return { brand, model, year, yearFrom, yearTo };
}

function labelOf(hit: GarageFuelSource): string {
  const where = hit.header ? `${hit.request} @ ${hit.header}` : hit.request;
  return hit.name && hit.name !== hit.request ? `${hit.name} (${where})` : where;
}

function readingOf(hit: GarageFuelSource): string {
  if (typeof hit.reading !== "number" || !Number.isFinite(hit.reading)) return "";
  const rounded = Math.round(hit.reading * 10) / 10;
  return hit.unit ? `${rounded} ${hit.unit}` : `${rounded}`;
}

export function FuelSourceControl({ car }: { car: GarageCar }) {
  const id = carKey(car);
  const connected = useSession((s) => s.connected);
  const currentCarId = useSession((s) => s.carId || s.vin);
  const isCurrent = connected && currentCarId !== "" && currentCarId === id;
  const search = useGarage((s) => s.fuelSearch[id]);
  const current = carValue("FuelSource", car);
  const busy = isCurrent && search?.searching === true;

  const run = async (family: boolean) => {
    if (!isCurrent) return;
    startFuelSearch(id);
    try {
      const who = await carForFuel(car);
      await call("detect_fuel_source", {
        carId: id,
        brand: who.brand,
        model: who.model,
        year: who.year,
        yearFrom: who.yearFrom,
        yearTo: who.yearTo,
        family,
      });
    } catch {
      failFuelSearch(id);
    }
  };

  const outcome = isCurrent ? search?.outcome : undefined;
  if (!current && !isCurrent) return null;
  return (
    <div className="garage-tank-size">
      <div className="garage-manual-vin">{tr("Tankstand aus dem Auto")}</div>
      {!current ? (
        <div className="small subtle">{tr("Fehlt in Caruspex der Tankstand, kannst du ihn hier suchen lassen. Dabei wird nur gelesen.")}</div>
      ) : null}
      {current ? (
        <div className="small">
          {current.standard ? <div>{tr("Das Auto meldet seinen Tankstand selbst.")}</div> : null}
          <div className={current.standard ? "subtle" : undefined}>{labelOf(current)}</div>
          {current.source ? <div className="subtle">{tr("Quelle: %1", current.source)}</div> : null}
          {current.unconfirmed ? <div className="subtle">{tr("unbestätigt")}</div> : null}
          {current.otherModels ? (
            <div className="subtle">{tr("Von anderen Modellen dieses Herstellers, für dieses Auto nicht bestätigt")}</div>
          ) : null}
          <label>
            <input
              type="checkbox"
              checked={current.enabled && !current.needsConfirmation}
              onChange={(e) => setFuelSourceEnabled(id, e.target.checked)}
            />
            {tr("Diesen Wert als Tankstand anzeigen")}
          </label>
          {needsTankSize(current, carValue("TankCapacity", car)) ? (
            <div className="garage-tank-size-hint">
              {tr("Dieser Wert kommt nicht in Prozent. Trage die Tankgröße ein, dann kann Caruspex den Tankstand zeigen.")}
            </div>
          ) : null}
          {current.needsConfirmation ? (
            <button type="button" className="btn" onClick={() => confirmFuelSource(id)}>
              {tr("Bestätigen")}
            </button>
          ) : null}
          <button type="button" className="btn" onClick={() => setFuelSource(id, undefined)}>
            {tr("Diesen Wert entfernen")}
          </button>
        </div>
      ) : null}
      {isCurrent ? (
        <button type="button" className="btn" disabled={busy} onClick={() => void run(false)}>
          {tr("Tankstand suchen")}
        </button>
      ) : null}
      {busy ? (
        <div className="small garage-tank-size-hint" role="status">
          {tr("Tankstand wird gesucht ...")}
        </div>
      ) : null}
      {!busy && outcome?.kind === "notConnected" ? (
        <div className="small garage-tank-size-hint" role="alert">
          {tr("Über diese Verbindung kann Caruspex den Tankstand nicht suchen. Das geht nur bei Autos, die auf OBD antworten.")}
        </div>
      ) : null}
      {!busy && outcome?.kind === "needModel" ? (
        <div className="small garage-tank-size-hint" role="alert">
          {tr("Marke und Baujahr sind nicht bekannt. Bitte das Auto im Katalog wählen.")}
        </div>
      ) : null}
      {!busy && outcome?.kind === "offerFamily" ? (
        <div className="small garage-tank-size-hint">
          <div>{tr("Für dieses Modell wurde kein Tankstand gefunden.")}</div>
          <div>{tr("Die Suche fragt Werte anderer Modelle dieses Herstellers aus denselben Jahren. Zündung einschalten und das Auto aufschließen. Steuergeräte, die die Alarmanlage auslösen können, werden nicht gefragt.")}</div>
          <button type="button" className="btn" disabled={busy} onClick={() => void run(true)}>
            {tr("Andere Modelle dieses Herstellers fragen")}
          </button>
        </div>
      ) : null}
      {!busy && outcome?.kind === "noneFound" ? (
        <div className="small garage-tank-size-hint" role="status">
          {tr("Kein Tankstand gefunden. Zeigt das Auto selbst einen an, melde es bitte.")}
        </div>
      ) : null}
      {!busy && outcome?.kind === "choose" ? (
        <div className="small garage-tank-size-hint" role="alert">
          <div>{tr("Mehrere Werte könnten der Tankstand sein. Wähle den, der zur Tankanzeige im Auto passt.")}</div>
          {outcome.choices.map((choice) => {
            const reading = readingOf(choice);
            return (
              <button
                key={`${choice.pack ?? ""}-${choice.header ?? ""}-${choice.request}-${choice.name}`}
                type="button"
                className="btn"
                onClick={() => chooseFuelHit(id, choice)}
              >
                {reading ? `${reading} · ` : ""}{labelOf(choice)} · {choice.source}
              </button>
            );
          })}
        </div>
      ) : null}
      {!busy && outcome?.kind === "selected" && outcome.needsConfirmation ? (
        <div className="small garage-tank-size-hint">
          <div>
            {readingOf(outcome.hit) ? `${readingOf(outcome.hit)} · ` : ""}
            {labelOf(outcome.hit)}
          </div>
          <div className="subtle">{tr("Von anderen Modellen dieses Herstellers, für dieses Auto nicht bestätigt")}</div>
          <div className="subtle">{outcome.hit.source}</div>
          <button
            type="button"
            className="btn"
            onClick={() => chooseFuelHit(id, { ...outcome.hit, otherModels: true })}
          >
            {tr("Übernehmen")}
          </button>
        </div>
      ) : null}
    </div>
  );
}
