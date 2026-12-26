// "Which model is it?" on the start page, when the VIN fits several.
import { Select } from "../../components/ui";
import { translator } from "../../i18n";
import { currentKey, modelKey } from "../../lib/vehicleIdentity";
import { chooseModel, useSession } from "../../state/session";
import { findCar, useGarage } from "../../state/garage";

const tr = translator("caruspex::DashboardPage");

export function ModelChoice() {
  const carId = useSession((s) => s.carId || s.vin);
  const choices = useSession((s) => s.identity?.choices);
  const saved = useGarage(() => currentKey(findCar(carId)?.model ?? ""));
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
