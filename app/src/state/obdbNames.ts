// OBDb names its values in English only, and there are more than 14,000 names.
// The ones many cars share and people look for have a name in every language
// here: first those the standard values have as well, then our own. The rest
// stays English, and "Alle Werte" says so.
import { translator } from "../i18n";

const tr = translator("caruspex::ValueNames");

// The standard value with the same meaning, by its key.
const STANDARD: Readonly<Record<string, number>> = {
  "odometer": 0xa6,
  "vehicle speed": 0x0d,
  "engine speed": 0x0c,
  "engine rpm": 0x0c,
  "engine oil temperature": 0x5c,
  "coolant temperature": 0x05,
  "engine coolant temperature": 0x05,
  "intake air temperature": 0x0f,
  "ambient air temperature": 0x46,
  "ambient temperature": 0x46,
  "barometric pressure": 0x33,
  "fuel level": 0x2f,
  "engine load": 0x04,
  "accelerator pedal position": 0x49,
  "control module voltage": 0x42,
};

const OWN: Readonly<Record<string, () => string>> = {
  "front left tire pressure": () => tr("Reifendruck vorne links"),
  "front right tire pressure": () => tr("Reifendruck vorne rechts"),
  "rear left tire pressure": () => tr("Reifendruck hinten links"),
  "rear right tire pressure": () => tr("Reifendruck hinten rechts"),
  "front left tire temperature": () => tr("Reifentemperatur vorne links"),
  "front right tire temperature": () => tr("Reifentemperatur vorne rechts"),
  "rear left tire temperature": () => tr("Reifentemperatur hinten links"),
  "rear right tire temperature": () => tr("Reifentemperatur hinten rechts"),
  "front left wheel speed": () => tr("Raddrehzahl vorne links"),
  "front right wheel speed": () => tr("Raddrehzahl vorne rechts"),
  "rear left wheel speed": () => tr("Raddrehzahl hinten links"),
  "rear right wheel speed": () => tr("Raddrehzahl hinten rechts"),
  "12v battery voltage": () => tr("12-Volt-Batterie, Spannung"),
  "12v battery current": () => tr("12-Volt-Batterie, Strom"),
  "12v battery temperature": () => tr("12-Volt-Batterie, Temperatur"),
  "hv battery voltage": () => tr("Fahrakku, Spannung"),
  "hv battery current": () => tr("Fahrakku, Strom"),
  "hv battery temperature": () => tr("Fahrakku, Temperatur"),
  "fuel temperature": () => tr("Kraftstofftemperatur"),
  "engine oil pressure": () => tr("Öldruck"),
  "engine torque": () => tr("Drehmoment des Motors"),
  "boost pressure": () => tr("Ladedruck"),
  "steering wheel angle": () => tr("Lenkwinkel"),
  "current gear": () => tr("Eingelegter Gang"),
  "gear": () => tr("Eingelegter Gang"),
  "brake pressure": () => tr("Bremsdruck"),
  "transmission fluid temperature": () => tr("Getriebeöltemperatur"),
  "automatic transmission fluid temperature": () => tr("Getriebeöltemperatur"),
  "cabin temperature": () => tr("Innenraumtemperatur"),
};

/** The name in the language of the app, undefined if there is only the
 *  English one. `standard`: the name of a standard value by its key. */
export function plainName(name: string, standard: (key: number) => string | undefined): string | undefined {
  const plain = name.trim().toLowerCase();
  const key = Object.hasOwn(STANDARD, plain) ? STANDARD[plain] : undefined;
  if (key !== undefined) return standard(key);
  return Object.hasOwn(OWN, plain) ? OWN[plain]!() : undefined;
}
