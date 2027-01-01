// Fuel below empty: where the gauge of this car ends, and how much the tank
// ever gave after that. Folded away, because most owners never need it.
import { useEffect, useState } from "react";
import type { GarageCar } from "../../api";
import { translator } from "../../i18n";
import { endsTyping } from "../../lib/typing";
import { fromShown, shownUnit, toShown, useUnits } from "../../lib/units";
import { carValue } from "../../state/carAccess";
import {
  carKey,
  isEmptyReading,
  isReserve,
  isSensorPoint,
  setFuelEmptyReading,
  setFuelGaugeStopsAt,
  setFuelReliableFrom,
  setFuelReserve,
} from "../../state/garage";

const tr = translator("caruspex::GaragePage");

// What the owner typed: undefined for an empty field, null for no number. A
// decimal comma is read like a point.
function parseNumber(text: string): number | undefined | null {
  const trimmed = text.trim();
  if (trimmed === "") return undefined;
  return /^\+?(\d+([.,]\d*)?|[.,]\d+)$/.test(trimmed) ? Number(trimmed.replace(",", ".")) : null;
}

export function parseEmptyReading(text: string): number | undefined | null {
  const percent = parseNumber(text);
  return percent === undefined || isEmptyReading(percent) ? percent : null;
}

export function parseSensorPoint(text: string): number | undefined | null {
  const value = parseNumber(text);
  return value === undefined || isSensorPoint(value) ? value : null;
}

export function parseReserve(text: string): number | undefined | null {
  const shown = parseNumber(text);
  if (shown === undefined || shown === null) return shown;
  const litres = fromShown(shown, "l");
  return isReserve(litres) ? litres : null;
}

function Field(props: {
  label: string;
  unit: string;
  stored: string;
  placeholder: string;
  wrong: string;
  parse: (text: string) => number | undefined | null;
  save: (value: number | undefined) => void;
}) {
  const { stored } = props;
  const [text, setText] = useState(stored);
  const [invalid, setInvalid] = useState(false);

  useEffect(() => {
    setText(stored);
    setInvalid(false);
  }, [stored]);

  const commit = () => {
    // Unchanged text keeps the value exactly, also when it is shown rounded.
    const value = text.trim() === stored ? undefined : props.parse(text);
    setInvalid(value === null);
    if (value === null || text.trim() === stored) return;
    props.save(value);
  };

  return (
    <>
      <label className="garage-manual-vin">
        {props.label}
        <span className="garage-tank-size-input">
          <input
            className="input"
            inputMode="decimal"
            value={text}
            placeholder={props.placeholder}
            aria-invalid={invalid || undefined}
            onChange={(e) => setText(e.target.value)}
            onBlur={commit}
            onKeyDown={(e) => {
              if (endsTyping(e)) e.currentTarget.blur();
            }}
          />
          <span className="subtle">{props.unit}</span>
        </span>
      </label>
      {invalid ? (
        <div className="small garage-tank-size-hint" role="alert">
          {props.wrong}
        </div>
      ) : null}
    </>
  );
}

export function FuelReserve({ car }: { car: GarageCar }) {
  useUnits();
  const id = carKey(car);
  const reading = carValue("FuelEmptyReading", car);
  const reserve = carValue("FuelReserveBelowEmpty", car);
  const stopsAt = carValue("FuelGaugeStopsAt", car);
  const reliableFrom = carValue("FuelReliableFrom", car);
  return (
    <details className="garage-tank-size">
      <summary>{tr("Reserve unter leer")}</summary>
      <p className="hint">
        {tr("Die Tankanzeige steht auf leer, bevor der Tank leer ist. Caruspex merkt sich, wie viel danach höchstens noch kam.")}
      </p>
      <Field
        key={id + "-empty"}
        label={tr("Tankanzeige bei leer")}
        unit="%"
        stored={reading === undefined ? "" : String(reading)}
        placeholder="0"
        wrong={tr("Bitte einen Wert von 0 bis unter 100 eingeben oder das Feld leer lassen.")}
        parse={parseEmptyReading}
        save={(percent) => setFuelEmptyReading(id, percent)}
      />
      <p className="hint">
        {tr("Wo der Tankgeber nicht mehr richtig misst, in dem Wert, den er vor einer Kalibrierkurve meldet. Ohne Kurve ist das der angezeigte Prozentwert.")}
      </p>
      <Field
        key={id + "-stops"}
        label={tr("Die Anzeige bleibt stehen bei")}
        unit=""
        stored={stopsAt === undefined ? "" : String(stopsAt)}
        placeholder={tr("noch nicht bekannt")}
        wrong={tr("Bitte eine Zahl eingeben oder das Feld leer lassen.")}
        parse={parseSensorPoint}
        save={(value) => setFuelGaugeStopsAt(id, value)}
      />
      <Field
        key={id + "-reliable"}
        label={tr("Zuverlässig ab")}
        unit=""
        stored={reliableFrom === undefined ? "" : String(reliableFrom)}
        placeholder={tr("noch nicht bekannt")}
        wrong={tr("Bitte eine Zahl eingeben oder das Feld leer lassen.")}
        parse={parseSensorPoint}
        save={(value) => setFuelReliableFrom(id, value)}
      />
      <Field
        key={id + "-reserve"}
        label={tr("Reserve unter leer")}
        unit={shownUnit("l")}
        stored={reserve === undefined ? "" : String(Number(toShown(reserve, "l").toFixed(2)))}
        placeholder={tr("noch nicht bekannt")}
        wrong={tr("Bitte eine Zahl ab 0 eingeben oder das Feld leer lassen.")}
        parse={parseReserve}
        save={(litres) => setFuelReserve(id, litres)}
      />
      {reserve !== undefined ? (
        <>
          <button className="btn" onClick={() => setFuelReserve(id, undefined)}>
            {tr("Gelernte Reserve zurücksetzen")}
          </button>
          <div className="small subtle garage-tank-size-hint">
            {tr("Nach einer Änderung der Tankanzeige bei leer oder der Quelle des Tankstands bitte prüfen, ob die Reserve noch stimmt.")}
          </div>
        </>
      ) : null}
      <div className="small garage-tank-size-hint">
        {tr("Das ist keine Garantie. Das Auto kann früher stehen bleiben, und eine trocken laufende Kraftstoffpumpe geht kaputt. Rechtzeitig tanken.")}
      </div>
    </details>
  );
}
