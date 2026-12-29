// What British inspectors found at cars of a generation, by age or mileage,
// next to the number for all cars. For the vehicle page and the used car
// check. Loaded when the card opens and dropped with it.
import { carValue } from "../state/carAccess";
import { useEffect, useState } from "react";
import { call } from "../api";
import type { DefectBand, DefectRow } from "../api";
import { translator } from "../i18n";
import { useUnits } from "../lib/units";
import { useGarage } from "../state/garage";
import {
  DEFECTS_LICENCE,
  DEFECTS_LICENCE_URL,
  averageText,
  bandName,
  bandOfYear,
  defectsLimits,
  defectsNotice,
  defectsOfVin,
  defectsSource,
  failedText,
  percent,
  type DefectsOfCar,
} from "../state/defects";
import { Button, Card, Segmented, Select } from "./ui";
import "./Defects.css";

const tr = translator("caruspex::Defects");

// So many rows before "show all".
const FIRST = 6;

// Each car gets a card of its own: the figures of the one before must not
// stand under the new name while its own load.
export function Defects({ generationId, year }: { generationId: number; year: number }) {
  return <GenerationDefects key={`${generationId}/${year}`} generationId={generationId} year={year} />;
}

function GenerationDefects({ generationId, year }: { generationId: number; year: number }) {
  const [car, setCar] = useState<DefectsOfCar | null>(null);
  useEffect(() => {
    let cancelled = false;
    call("vehicle_defects", { generationId })
      .then((data) => !cancelled && setCar({ data, year }))
      .catch(() => !cancelled && setCar(null));
    return () => {
      cancelled = true;
    };
  }, [generationId, year]);
  return car && car.data.bands.length > 0 ? <DefectsCard car={car} /> : null;
}

export function DefectsOfVin({ vin, year }: { vin: string; year: number }) {
  // Which model it is may be answered while this is open.
  const model = useGarage((s) => carValue("Model", s.cars.find((c) => c.vin === vin)) ?? "");
  return <VinDefects key={`${vin}/${year}/${model}`} vin={vin} year={year} />;
}

function VinDefects({ vin, year }: { vin: string; year: number }) {
  const [car, setCar] = useState<DefectsOfCar | null>(null);
  useEffect(() => {
    let cancelled = false;
    defectsOfVin(vin, year)
      .then((d) => !cancelled && setCar(d))
      .catch(() => !cancelled && setCar(null));
    return () => {
      cancelled = true;
    };
  }, [vin, year]);
  return car && car.data.bands.length > 0 ? <DefectsCard car={car} /> : null;
}

function DefectsCard({ car }: { car: DefectsOfCar }) {
  useUnits();
  const { bands, year } = car.data;
  const [shown, setShown] = useState<DefectBand>(() => bandOfYear(bands, car.year) ?? bands[0]!);
  const [all, setAll] = useState(false);
  const same = bands.filter((b) => b.mileage === shown.mileage);
  const both = same.length < bands.length;
  const often = shown.defects.filter((d) => d.moreOften);
  const rows = all ? shown.defects : shown.defects.slice(0, FIRST);
  const scale = Math.max(...shown.defects.map((d) => Math.max(d.share, d.average)), 1);
  const list = (defects: DefectRow[]) => (
    <ul className="defects-list">
      {defects.map((d) => (
        <li key={d.name}>
          <span className="defects-name">{d.name}</span>
          <span className="num defects-share">{percent(d.share)}</span>
          <span className="defects-bar" aria-hidden>
            <span style={{ width: `${(100 * d.share) / scale}%` }} />
            <i style={{ insetInlineStart: `${(100 * d.average) / scale}%` }} />
          </span>
          <span className="hint num defects-average">{averageText(d.average)}</span>
        </li>
      ))}
    </ul>
  );
  const first = rows.filter((d) => d.moreOften);
  const rest = rows.filter((d) => !d.moreOften);
  return (
    <Card className="defects fade-in" icon="list" title={tr("Typische Mängel dieser Baureihe")}>
      <p className="subtle defects-line">{defectsNotice(year)}</p>
      <div className="defects-choice">
        {both ? (
          <Segmented
            value={shown.mileage ? "km" : "age"}
            options={[
              { value: "age", label: tr("Nach Alter") },
              { value: "km", label: tr("Nach Kilometerstand") },
            ]}
            onChange={(v) => {
              const other = v === "km" ? bands.find((b) => b.mileage) : bandOfYear(bands, car.year);
              if (other) setShown(other);
            }}
          />
        ) : null}
        <Select
          aria-label={shown.mileage ? tr("Kilometerstand") : tr("Alter")}
          value={shown.from}
          options={same.map((b) => ({ value: b.from, label: bandName(b) }))}
          onChange={(from) => setShown(same.find((b) => b.from === from) ?? shown)}
        />
      </div>
      <p className="defects-line">{failedText(shown)}</p>
      {often.length > 0 ? <h4 className="defects-head">{tr("Häufiger als bei anderen Autos")}</h4> : null}
      {list(first)}
      {rest.length > 0 ? (
        <h4 className="defects-head">{often.length > 0 ? tr("Weitere Mängel") : tr("Am häufigsten gefunden")}</h4>
      ) : null}
      {list(rest)}
      {shown.defects.length > FIRST ? (
        <div>
          <Button variant="ghost" onClick={() => setAll(!all)}>
            {all ? tr("Weniger anzeigen") : tr("Alle %1 anzeigen", shown.defects.length)}
          </Button>
        </div>
      ) : null}
      <p className="hint defects-line">{defectsLimits(shown)}</p>
      <p className="hint defects-line">
        {`${defectsSource(year)} `}
        <a
          href={DEFECTS_LICENCE_URL}
          lang="en"
          dir="ltr"
          onClick={(e) => {
            e.preventDefault();
            void call("open_url", { url: DEFECTS_LICENCE_URL });
          }}
        >
          {DEFECTS_LICENCE}
        </a>
      </p>
    </Card>
  );
}
