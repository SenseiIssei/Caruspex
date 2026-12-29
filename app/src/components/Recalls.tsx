// The recalls known for a generation and year, for the vehicle page and the
// used car check. Loaded when the card opens and dropped with it.
import { carValue } from "../state/carAccess";
import { useEffect, useState } from "react";
import { call } from "../api";
import type { VehicleRecall, VehicleRecalls } from "../api";
import { translator } from "../i18n";
import { useGarage } from "../state/garage";
import { byMarket, recallDanger, recallDate, recallsNotice, recallsOfVin, recallsSource } from "../state/recalls";
import { FindingRow } from "./Tiles";
import { Button, Card } from "./ui";
import "./Recalls.css";

const tr = translator("caruspex::Recalls");

// So many rows before "show all".
const FIRST = 5;

export function Recalls({ generationId, year }: { generationId: number; year: number }) {
  const [data, setData] = useState<VehicleRecalls | null>(null);
  useEffect(() => {
    let cancelled = false;
    call("vehicle_recalls", { generationId, year })
      .then((d) => !cancelled && setData(d))
      .catch(() => !cancelled && setData(null));
    return () => {
      cancelled = true;
    };
  }, [generationId, year]);
  return data ? <RecallsCard data={data} key={`${generationId}/${year}`} /> : null;
}

export function RecallsOfVin({ vin, year }: { vin: string; year: number }) {
  const [data, setData] = useState<VehicleRecalls | null>(null);
  // Which model it is may be answered while this is open.
  const model = useGarage((s) => carValue("Model", s.cars.find((c) => c.vin === vin)) ?? "");
  useEffect(() => {
    let cancelled = false;
    recallsOfVin(vin, year)
      .then((d) => !cancelled && setData(d))
      .catch(() => !cancelled && setData(null));
    return () => {
      cancelled = true;
    };
  }, [vin, year, model]);
  return data ? <RecallsCard data={data} key={`${vin}/${year}/${model}`} /> : null;
}

function RecallsCard({ data }: { data: VehicleRecalls }) {
  const [all, setAll] = useState(false);
  const [abroad, setAbroad] = useState(false);
  const [open, setOpen] = useState("");
  const { own, others } = byMarket(data);
  const list = (recalls: VehicleRecall[]) => (
    <div className="recalls-list">
      {recalls.map((r) => (
        <RecallRow key={r.number} recall={r} open={open === r.number} onToggle={() => setOpen(open === r.number ? "" : r.number)} />
      ))}
    </div>
  );
  return (
    <Card
      className="recalls fade-in"
      icon="alert"
      title={own.length > 0 ? tr("Rückrufe dieser Baureihe: %1", own.length) : tr("Rückrufe dieser Baureihe")}
    >
      <p className="subtle recalls-notice">{recallsNotice(data.recalls.length)}</p>
      {own.length > 0 ? list(all ? own : own.slice(0, FIRST)) : null}
      {own.length > FIRST ? (
        <div>
          <Button variant="ghost" onClick={() => setAll(!all)}>
            {all ? tr("Weniger anzeigen") : tr("Alle %1 anzeigen", own.length)}
          </Button>
        </div>
      ) : null}
      {others.length > 0 ? (
        <div>
          <Button variant="ghost" icon={abroad ? "chevron-down" : "chevron-right"} aria-expanded={abroad} onClick={() => setAbroad(!abroad)}>
            {tr("Rückrufe aus einem anderen Land: %1", others.length)}
          </Button>
        </div>
      ) : null}
      {abroad ? (
        <>
          <p className="hint recalls-notice">{tr("Autos für andere Länder können anders gebaut sein.")}</p>
          {list(others)}
        </>
      ) : null}
      <div className="hint">{recallsSource(data.day)}</div>
    </Card>
  );
}

function RecallRow({ recall: r, open, onToggle }: { recall: VehicleRecall; open: boolean; onToggle: () => void }) {
  const danger = recallDanger(r);
  return (
    <>
      <FindingRow
        icon={open ? "chevron-down" : "chevron-right"}
        tint={r.doNotDrive || r.parkOutside ? "var(--bad)" : "var(--accent)"}
        title={r.part}
        text={
          <>
            {danger ? <div>{danger}</div> : null}
            <div>{[recallDate(r), r.countryName, r.number].filter(Boolean).join(", ")}</div>
          </>
        }
        onClick={onToggle}
      />
      {open ? (
        <div className="recalls-more">
          <p className="hint recalls-notice">
            {r.language === "nl" ? tr("Auszug aus dem amtlichen Text, auf Niederländisch:") : tr("Auszug aus dem amtlichen Text, auf Englisch:")}
          </p>
          <p className="recalls-text selectable" lang={r.language} dir="ltr">
            {r.text}
          </p>
          <div className="hint">
            {r.yearFrom === r.yearTo
              ? tr("Betroffen sind Autos aus dem Jahr %1.", r.yearFrom)
              : tr("Betroffen sind Autos aus den Jahren %1 bis %2.", r.yearFrom, r.yearTo)}
          </div>
          <Button icon="search" onClick={() => void call("open_url", { url: r.url })}>
            {tr("Amtliche Seite öffnen")}
          </Button>
        </div>
      ) : null}
    </>
  );
}
