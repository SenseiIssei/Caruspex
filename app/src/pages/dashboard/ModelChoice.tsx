// "Which model is it?" on the start page, when the VIN fits several or the car
// tells none.
import { carValue } from "../../state/carAccess";
import { Button, Select } from "../../components/ui";
import { translator } from "../../i18n";
import { currentKey, modelKey } from "../../lib/vehicleIdentity";
import { navigate } from "../../shell/nav";
import { chooseModel, useSession } from "../../state/session";
import { findCar, useGarage } from "../../state/garage";

const tr = translator("caruspex::DashboardPage");

export function ModelChoice() {
  const carId = useSession((s) => s.carId || s.vin);
  const choices = useSession((s) => s.identity?.choices);
  const saved = useGarage(() => currentKey(carValue("Model", findCar(carId)) ?? ""));
  const known = useSession((s) => s.identity?.known === true);
  // Only once the car was asked and the garage has had its say.
  const noVin = useSession((s) => !s.vin && s.lastFingerprint !== null && s.pendingIdPrompt === null && !s.j1939);
  const unitVin = useSession((s) => (s.vin ? null : s.unitVin));
  if (noVin || unitVin) {
    return (
      <div className="dash-model">
        {unitVin ? <span className="subtle selectable">{unitVin.text}</span> : null}
        {known || unitVin?.vin ? null : <span className="subtle">{tr("Dieses Auto nennt keine Fahrgestellnummer. Mit dem Modell findet Caruspex mehr Steuergeräte und Werte.")}</span>}
        <Button icon="car" onClick={() => navigate("vehicles")}>
          {known ? tr("Modell ändern") : tr("Modell wählen")}
        </Button>
      </div>
    );
  }
  if (!choices || choices.length === 0) return null;
  const chosen = choices.some((g) => modelKey(g) === saved) ? saved : "";
  const options = choices.map((g) => ({ value: modelKey(g), label: g.displayName }));
  if (!chosen) options.unshift({ value: "", label: tr("Bitte wählen") });
  return (
    <label className="dash-model">
      <span className="subtle">
        {chosen ? tr("Dein Modell") : tr("Die Fahrgestellnummer passt zu %1 Modellen. Welches ist es?", choices.length)}
      </span>
      <Select
        value={chosen}
        options={options}
        onChange={(key: string) => {
          const picked = choices.find((g) => modelKey(g) === key);
          if (picked) void chooseModel(picked);
        }}
      />
    </label>
  );
}
