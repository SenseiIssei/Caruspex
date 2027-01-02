// The vehicle identification prompt at connect time, driven by
// session.pendingIdPrompt. It can come up on any page, so it is there from the
// start; the garage dialogs (dialogs.tsx) load with the Garage page.
import { carValue } from "../../state/carAccess";
import { useMemo, useState } from "react";
import type { VehicleIdentifiedEvent } from "../../api";
import { Modal } from "../../components/Modal";
import { Button, Check, Note, Select, TextInput } from "../../components/ui";
import { translator } from "../../i18n";
import { cannotConfirmAutomatically, carKey, createManualCar, setDedicatedAdapter, updateCarFingerprint, useGarage } from "../../state/garage";
import { dismissIdPrompt, selectGarageCar, useSession } from "../../state/session";
import { FormRow, UNCONFIRMABLE_TEXT } from "./dialogForm";

const tr = translator("caruspex::GaragePage");

const NEW_CAR_SENTINEL = "__new__";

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
