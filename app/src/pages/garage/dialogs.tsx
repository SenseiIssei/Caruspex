// The dialogs of the garage: a service item, a service done, a fill-up.
import { carValue } from "../../state/carAccess";
import { useId, useMemo, useState, type ReactNode } from "react";
import type { CarFingerprint, GarageService, VehicleIdentifiedEvent } from "../../api";
import { Modal } from "../../components/Modal";
import { Button, Check, FieldLabel, Note, NumberInput, Select, TextInput } from "../../components/ui";
import { translator } from "../../i18n";
import { fromShown, MAX_PRICE, priceFromShown, priceToShown, priceUnit, shownUnit, toShown, usualPrice } from "../../lib/units";
import { addFuel, cannotConfirmAutomatically, carKey, createManualCar, findCar, isoDate, markServiceDone, serviceTemplates, setDedicatedAdapter, setService, updateCarFingerprint, useGarage } from "../../state/garage";
import { lastFillPrice } from "../../state/fuelPrice";
import { dismissIdPrompt, selectGarageCar, useSession } from "../../state/session";
import { cancelText } from "./shared";

const tr = translator("caruspex::GaragePage");

function DialogFooter({ onOk, onCancel, okDisabled }: { onOk: () => void; onCancel: () => void; okDisabled?: boolean }) {
  return (
    <>
      <Button onClick={onCancel}>{cancelText()}</Button>
      <Button variant="primary" onClick={onOk} disabled={okDisabled}>
        OK
      </Button>
    </>
  );
}

function FormRow({ label, children }: { label: ReactNode; children: ReactNode }) {
  const id = useId();
  return (
    <FieldLabel.Provider value={id}>
      <div className="form-label" id={id}>
        {label}
      </div>
      <div className="garage-form-control">{children}</div>
    </FieldLabel.Provider>
  );
}

// A distance: typed in the unit of the user, kept in kilometres.
function DistanceInput({ km, max, step, none, onChange }: { km: number; max: number; step?: number; none?: string; onChange: (km: number) => void }) {
  return (
    <NumberInput
      value={toShown(km, "km")}
      min={0}
      max={max}
      step={step}
      suffix={km === 0 && none ? none : shownUnit("km")}
      onChange={(v) => onChange(fromShown(v, "km"))}
    />
  );
}

// A usual interval as a round number of miles too, never more than it was.
const roundInterval = (km: number): number => (shownUnit("km") === "km" ? km : fromShown(Math.floor(toShown(km, "km") / 1000) * 1000, "km"));

// "Wartung hinzufügen", also used to change an existing item.
export function ServiceDialog({ vin, odometer, edit, onClose }: { vin: string; odometer: number; edit: GarageService | null; onClose: () => void }) {
  const templates = useMemo(() => serviceTemplates(), []);
  const startIndex = edit ? templates.findIndex((s) => s.title === edit.title) : 0;
  const [kind, setKind] = useState(startIndex >= 0 ? startIndex : templates.length);
  const custom = kind >= templates.length;
  const [title, setTitle] = useState(edit ? edit.title : (templates[0]?.title ?? ""));
  const [km, setKm] = useState(edit ? edit.intervalKm : roundInterval(templates[0]?.intervalKm ?? 0));
  const [months, setMonths] = useState(edit ? edit.intervalMonths : (templates[0]?.intervalMonths ?? 0));
  const [known, setKnown] = useState(edit ? !!edit.lastDate || edit.lastKm >= 0 : false);
  const [lastDate, setLastDate] = useState(edit?.lastDate || isoDate());
  const [lastKm, setLastKm] = useState(edit && edit.lastKm >= 0 ? edit.lastKm : odometer > 0 ? Math.round(odometer) : 0);

  const pickKind = (index: number) => {
    setKind(index);
    const tpl = templates[index];
    setTitle(tpl ? tpl.title : "");
    if (tpl) {
      setKm(roundInterval(tpl.intervalKm));
      setMonths(tpl.intervalMonths);
    }
  };

  const accept = () => {
    if (!title.trim()) {
      onClose();
      return;
    }
    setService(vin, {
      id: edit?.id ?? "",
      title: title.trim(),
      intervalKm: Math.max(0, Math.round(km)),
      intervalMonths: Math.max(0, Math.round(months)),
      lastDate: known ? lastDate : "",
      lastKm: known ? (lastKm > 0 ? lastKm : -1) : -1,
      note: edit?.note ?? "",
    });
    onClose();
  };

  return (
    <Modal
      small
      icon="wrench"
      title={edit ? tr("Wartung bearbeiten") : tr("Wartung hinzufügen")}
      onClose={onClose}
      footer={<DialogFooter onOk={accept} onCancel={onClose} />}
    >
      <div className="form garage-form">
        <FormRow label={tr("Art")}>
          <Select
            value={kind}
            options={[...templates.map((s, i) => ({ value: i, label: s.title })), { value: templates.length, label: tr("Eigener Eintrag") }]}
            onChange={pickKind}
          />
        </FormRow>
        <FormRow label={tr("Bezeichnung")}>
          <TextInput value={title} onChange={setTitle} disabled={!custom} />
        </FormRow>
        <FormRow label={tr("Alle")}>
          <DistanceInput km={km} max={1000000} step={1000} none={tr("nicht nach Strecke")} onChange={setKm} />
        </FormRow>
        <FormRow label={tr("oder alle")}>
          <NumberInput
            value={months}
            min={0}
            max={240}
            suffix={months === 0 ? tr("nicht nach Zeit") : tr(" Monate").trim()}
            onChange={setMonths}
          />
        </FormRow>
        <FormRow
          label={
            <Check checked={known} onChange={setKnown}>
              {tr("Zuletzt erledigt am")}
            </Check>
          }
        >
          <input className="input" type="date" value={lastDate} aria-label={tr("Zuletzt erledigt am")} onChange={(e) => e.target.value && setLastDate(e.target.value)} />
        </FormRow>
        <FormRow label={tr("bei Kilometerstand")}>
          <DistanceInput km={lastKm} max={2000000} none={tr("unbekannt")} onChange={setLastKm} />
        </FormRow>
      </div>
    </Modal>
  );
}

export function DoneDialog({ vin, service, odometer, onClose }: { vin: string; service: GarageService; odometer: number; onClose: () => void }) {
  const [date, setDate] = useState(isoDate());
  const [km, setKm] = useState(odometer >= 0 ? Math.round(odometer) : 0);
  const accept = () => {
    markServiceDone(vin, service.id, date, km > 0 ? km : -1);
    onClose();
  };
  return (
    <Modal small icon="check" title={tr("%1 erledigt", service.title)} onClose={onClose} footer={<DialogFooter onOk={accept} onCancel={onClose} />}>
      <div className="form garage-form">
        <FormRow label={tr("Datum")}>
          <input className="input" type="date" value={date} aria-label={tr("Datum")} onChange={(e) => e.target.value && setDate(e.target.value)} />
        </FormRow>
        <FormRow label={tr("Kilometerstand")}>
          <DistanceInput km={km} max={2000000} onChange={setKm} />
        </FormRow>
      </div>
    </Modal>
  );
}

export function FuelDialog({ vin, odometer, onClose }: { vin: string; odometer: number; onClose: () => void }) {
  const [date, setDate] = useState(isoDate());
  const [km, setKm] = useState(odometer > 0 ? Math.round(odometer) : 0);
  const [litres, setLitres] = useState(0);
  const [price, setPrice] = useState(() => lastFillPrice(findCar(vin)) ?? usualPrice());
  const [full, setFull] = useState(true);
  const accept = () => {
    if (litres > 0) {
      addFuel(vin, { date, odometerKm: km > 0 ? km : -1, litres, pricePerLitre: price, full });
    }
    onClose();
  };
  return (
    <Modal small icon="fuel" title={tr("Tankfüllung eintragen")} onClose={onClose} footer={<DialogFooter onOk={accept} onCancel={onClose} />}>
      <div className="form garage-form">
        <FormRow label={tr("Datum")}>
          <input className="input" type="date" value={date} aria-label={tr("Datum")} onChange={(e) => e.target.value && setDate(e.target.value)} />
        </FormRow>
        <FormRow label={tr("Kilometerstand")}>
          <DistanceInput km={km} max={2000000} onChange={setKm} />
        </FormRow>
        <FormRow label={tr("Menge")}>
          <NumberInput
            value={toShown(litres, "l")}
            min={0}
            max={500}
            step={0.01}
            decimals={2}
            suffix={shownUnit("l")}
            onChange={(v) => setLitres(fromShown(v, "l"))}
          />
        </FormRow>
        <FormRow label={tr("Preis")}>
          <NumberInput
            value={priceToShown(price)}
            min={0}
            max={MAX_PRICE}
            step={0.001}
            decimals={3}
            suffix={priceUnit()}
            onChange={(v) => setPrice(priceFromShown(v))}
          />
        </FormRow>
        <div className="full">
          <Check checked={full} onChange={setFull}>
            {tr("voll getankt")}
          </Check>
        </div>
      </div>
    </Modal>
  );
}

const NEW_CAR_SENTINEL = "__new__";

// Create a garage car without a VIN.
// `fingerprint` is the fingerprint of the connected car, when the new car is
// created for it ("Not this vehicle, save as new car"). The connected adapter
// is not passed on, so a dedicated binding of another car stays where it is.
export function ManualCarDialog({
  onClose,
  onCreated,
  fingerprint,
}: {
  onClose: () => void;
  onCreated: (id: string) => void;
  fingerprint?: CarFingerprint;
}) {
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [vin, setVin] = useState("");

  const accept = () => {
    if (!name.trim()) return;
    const id = createManualCar(name, description, fingerprint, undefined, vin);
    onCreated(id);
    onClose();
  };

  return (
    <Modal
      small
      icon="car"
      title={tr("Auto ohne Fahrgestellnummer anlegen")}
      onClose={onClose}
      footer={<DialogFooter onOk={accept} onCancel={onClose} okDisabled={!name.trim()} />}
    >
      <div className="form garage-form">
        <FormRow label={tr("Name")}>
          <TextInput value={name} onChange={setName} autoFocus />
        </FormRow>
        <FormRow label={tr("Beschreibung")}>
          <TextInput value={description} onChange={setDescription} />
        </FormRow>
        <FormRow label={tr("Fahrgestellnummer (freiwillig)")}>
          <TextInput value={vin} onChange={setVin} />
        </FormRow>
      </div>
      <Note icon="alert" tone="var(--warn)">
        {tr(UNCONFIRMABLE_TEXT)}
      </Note>
    </Modal>
  );
}

// Shown when a car has no VIN and no fingerprint, so it cannot be recognised
// again from what the vehicle answers.
export const UNCONFIRMABLE_TEXT =
  "Caruspex erkennt dieses Auto nicht von selbst wieder, denn es meldet keine Fahrgestellnummer. Lass am besten immer denselben Adapter darin stecken und ordne ihn dem Auto fest zu. Geht er kaputt, kannst du ihn später durch einen anderen ersetzen.";

// Connect-time vehicle identification prompt driven by session.pendingIdPrompt.
export function VehicleIdPromptHost() {
  const prompt = useSession((s) => s.pendingIdPrompt);
  // What was picked or typed belongs to this question: the next car starts
  // with an empty form, also when the link was lost before an answer.
  const [asked, setAsked] = useState({ prompt, number: 0 });
  if (asked.prompt !== prompt) setAsked({ prompt, number: asked.number + 1 });
  return prompt ? <VehicleIdPrompt key={asked.number} prompt={prompt} /> : null;
}

function VehicleIdPrompt({ prompt }: { prompt: VehicleIdentifiedEvent }) {
  const cars = useGarage((s) => s.cars);
  const [choice, setChoice] = useState("");
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [dedicated, setDedicated] = useState(false);

  const orderedCars = useMemo(() => {
    const cand = new Set(prompt.candidates);
    return [...cars].sort((a, b) => {
      const ka = carKey(a);
      const kb = carKey(b);
      const ca = ka === prompt.carId ? 0 : cand.has(ka) ? 1 : 2;
      const cb = kb === prompt.carId ? 0 : cand.has(kb) ? 1 : 2;
      return ca - cb;
    });
  }, [cars, prompt]);

  const defaultChoice =
    prompt.outcome === "confirmMovedAdapter" && prompt.carId
      ? prompt.carId
      : prompt.outcome === "chooseAmong" && orderedCars[0]
        ? carKey(orderedCars[0])
        : NEW_CAR_SENTINEL;
  const activeChoice = choice || defaultChoice;
  const creatingNew = activeChoice === NEW_CAR_SENTINEL;

  const resetAndClose = () => {
    setChoice("");
    setName("");
    setDescription("");
    setDedicated(false);
    dismissIdPrompt();
  };

  const accept = () => {
    let targetId = activeChoice;
    if (creatingNew) {
      if (!name.trim()) return;
      targetId = createManualCar(name, description, prompt.fingerprint);
    } else {
      updateCarFingerprint(targetId, prompt.fingerprint, true);
    }
    if (dedicated && prompt.adapter) {
      setDedicatedAdapter(targetId, prompt.adapter);
    }
    selectGarageCar(targetId);
    setChoice("");
    setName("");
    setDescription("");
    setDedicated(false);
  };

  const title =
    prompt.outcome === "confirmMovedAdapter"
      ? tr("Fester Adapter in anderem Fahrzeug?")
      : prompt.outcome === "chooseAmong"
        ? tr("Welches Fahrzeug ist verbunden?")
        : tr("Fahrzeug zuordnen");

  const intro =
    prompt.outcome === "confirmMovedAdapter"
      ? tr("Dieser feste Adapter gehört zu einem anderen Fahrzeug, aber die Daten passen zu einem gespeicherten Auto. Bestätige die Zuordnung.")
      : prompt.outcome === "chooseAmong"
        ? tr("Mehrere Fahrzeuge in deiner Garage passen zu diesem Anschluss. Wähle das passende aus oder lege ein neues an.")
        : tr("Dieses Auto liefert keine Fahrgestellnummer. Ordne es einem Fahrzeug in deiner Garage zu oder lege ein neues an.");

  const options = [
    ...orderedCars.map((c) => ({
      value: carKey(c),
      label: carValue("Name", c) || c.vin || tr("Unbekanntes Fahrzeug"),
    })),
    { value: NEW_CAR_SENTINEL, label: tr("Neues Fahrzeug anlegen") },
  ];

  return (
    <Modal
      small
      icon={prompt.adapterMismatch ? "alert" : "car"}
      title={title}
      onClose={resetAndClose}
      footer={
        <>
          <Button onClick={resetAndClose}>{tr("Später")}</Button>
          <Button variant="primary" onClick={accept} disabled={creatingNew && !name.trim()}>
            OK
          </Button>
        </>
      }
    >
      <div className="stack">
        {prompt.adapterMismatch && prompt.outcome !== "confirmMovedAdapter" ? (
          <Note icon="alert" tone="var(--warn)">
            {tr("Dieser feste Adapter scheint in einem anderen Fahrzeug zu stecken.")}
          </Note>
        ) : null}
        <p className="subtle">{intro}</p>
        <div className="form garage-form">
          <FormRow label={tr("Fahrzeug")}>
            <Select value={activeChoice} options={options} onChange={setChoice} />
          </FormRow>
          {creatingNew ? (
            <>
              <FormRow label={tr("Name")}>
                <TextInput value={name} onChange={setName} autoFocus />
              </FormRow>
              <FormRow label={tr("Beschreibung")}>
                <TextInput value={description} onChange={setDescription} />
              </FormRow>
            </>
          ) : null}
        </div>
        {creatingNew && cannotConfirmAutomatically({ vin: "", fingerprint: prompt.fingerprint }) ? (
          <Note icon="alert" tone="var(--warn)">
            {tr(UNCONFIRMABLE_TEXT)}
          </Note>
        ) : null}
        {prompt.adapter ? (
          <Check checked={dedicated} onChange={setDedicated}>
            {prompt.outcome === "confirmMovedAdapter"
              ? tr("Feste Adapter-Zuordnung auf dieses Fahrzeug umstellen")
              : tr("Dieser Adapter bleibt fest in diesem Fahrzeug")}
          </Check>
        ) : null}
      </div>
    </Modal>
  );
}
