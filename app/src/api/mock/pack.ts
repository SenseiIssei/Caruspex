// The built-in demo vehicle packs, as the browser mock lists them for the
// vehicle choice on the Connect page. The browser mock does not interpret
// packs: it keeps the built-in demo car, as before.

import { coreLanguage } from "./core";

export interface PackInfo {
  id: string;
  name: string;
  protocol: string;
}

// The names as crates/caruspex-demo/packs has them: German, English for every
// other language (VehiclePack::display_name).
const PACK_LIST = [
  { id: "demo-car", de: "Demo-Auto", en: "Demo car", protocol: "6" },
  { id: "demo-car-healthy", de: "Demo-Auto, gesund", en: "Demo car, healthy", protocol: "6" },
  { id: "demo-car-vacuum-leak", de: "Demo-Auto, Falschluft (P0171)", en: "Demo car, vacuum leak (P0171)", protocol: "6" },
  { id: "demo-car-misfire", de: "Demo-Auto, Aussetzer Zylinder 3 (P0303)", en: "Demo car, misfire on cylinder 3 (P0303)", protocol: "6" },
  { id: "demo-car-worn-catalyst", de: "Demo-Auto, müder Kat (P0420)", en: "Demo car, worn catalyst (P0420)", protocol: "6" },
  { id: "demo-car-weak-battery", de: "Demo-Auto, schwache Batterie (P0562)", en: "Demo car, weak battery (P0562)", protocol: "6" },
  { id: "demo-car-stuck-thermostat", de: "Demo-Auto, hängendes Thermostat (P0128)", en: "Demo car, thermostat stuck open (P0128)", protocol: "6" },
  { id: "demo-truck", de: "Demo-Lkw", en: "Demo truck", protocol: "A" },
  { id: "j1850-pwm-no-vin", de: "J1850 PWM ohne Fahrgestellnummer", en: "J1850 PWM without VIN", protocol: "1" },
  { id: "j1850-vpw", de: "J1850 VPW", en: "J1850 VPW", protocol: "2" },
  { id: "iso9141-no-vin", de: "ISO 9141-2 ohne Fahrgestellnummer", en: "ISO 9141-2 without VIN", protocol: "3" },
  { id: "can29-two-units", de: "CAN 29 Bit mit zwei Steuergeräten", en: "CAN 29 bit with two units", protocol: "7" },
  { id: "refuel-and-disconnect", de: "Tanken und Verbindungsabbruch", en: "Refuel and disconnect", protocol: "6" },
  { id: "kwp-fast", de: "KWP2000 Schnellstart", en: "KWP2000 fast init", protocol: "5" },
  { id: "multi-ecu-legacy", de: "Zwei Steuergeräte auf J1850 VPW", en: "Two units on J1850 VPW", protocol: "2" },
  { id: "intermittent-faults", de: "Zeitweise Fehler", en: "Intermittent faults", protocol: "6" },
  { id: "wrong-fuel-sender", de: "Falscher Tankgeber", en: "Wrong fuel sender", protocol: "6" },
  { id: "random-drive-car", de: "Auto mit zufälliger Fahrt und Formelphysik", en: "Randomized demo car (formula physics & route)", protocol: "6" },
  { id: "tank-sim-random-van", de: "Transporter mit Tanksimulation (J1850 PWM, realistisches Rauschen)", en: "Tank simulator van (J1850 PWM, realistic noise, from formulas)", protocol: "1" },
  { id: "tank-sim-random-van-low-noise", de: "Transporter mit Tanksimulation (J1850 PWM, geringes Rauschen)", en: "Tank simulator van (J1850 PWM, low noise, from formulas)", protocol: "1" },
];

export function builtinPackList(): PackInfo[] {
  const german = coreLanguage() === "de";
  return PACK_LIST.map(({ id, de, en, protocol }) => ({ id, name: german ? de : en, protocol }));
}
