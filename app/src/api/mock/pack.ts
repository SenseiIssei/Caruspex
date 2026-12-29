// The built-in demo vehicle packs, as the browser mock lists them for the
// vehicle choice on the Connect page. The browser mock does not interpret
// packs: it keeps the built-in demo car, as before.

export interface PackInfo {
  id: string;
  name: string;
  protocol: string;
}

const PACK_LIST: PackInfo[] = [
  { id: "j1850-pwm-no-vin", name: "J1850 PWM without VIN", protocol: "1" },
  { id: "j1850-vpw", name: "J1850 VPW", protocol: "2" },
  { id: "iso9141-no-vin", name: "ISO 9141-2 without VIN", protocol: "3" },
  { id: "can29-two-units", name: "CAN 29 bit with two units", protocol: "7" },
  { id: "refuel-and-disconnect", name: "Refuel and disconnect", protocol: "6" },
  { id: "kwp-fast", name: "KWP2000 fast init", protocol: "5" },
  { id: "multi-ecu-legacy", name: "Two units on J1850 VPW", protocol: "2" },
  { id: "intermittent-faults", name: "Intermittent faults", protocol: "6" },
  { id: "wrong-fuel-sender", name: "Wrong fuel sender", protocol: "6" },
];

export function builtinPackList(): PackInfo[] {
  return PACK_LIST;
}
