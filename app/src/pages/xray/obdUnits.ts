// Which control unit of the X-ray view a fault of the OBD memory belongs to.
import type { FaultRow, UdsEcuRow } from "../../api";
import { t } from "../../i18n";
import { EcuKind, type EcuInput } from "../../xray/layout";
import { unitKey } from "./names";

const VD = "caruspex::VehicleDiagram";

export type Sender = { address: string; kind: "engine" | "gearbox" | "other" };

// "Getriebe (18DAF118)" -> the gearbox, by the same rules as ecu_address.rs:
// 7E8 and 7E9 with 11 bits, else the source byte, 10 to 17 for the engine and
// 18 to 1F for the gearbox. Without an address (headers off) it is the engine,
// the one unit that always answers.
export function senderOf(ecu: string): Sender {
  const address = /\(([0-9A-Fa-f]{2}|[0-9A-Fa-f]{3}|[0-9A-Fa-f]{8})\)/.exec(ecu)?.[1]?.toUpperCase() ?? "";
  if (!address) return { address, kind: "engine" };
  if (address.length === 3) return { address, kind: address === "7E8" ? "engine" : address === "7E9" ? "gearbox" : "other" };
  const source = Number.parseInt(address.slice(-2), 16);
  return { address, kind: source >= 0x10 && source <= 0x17 ? "engine" : source >= 0x18 && source <= 0x1f ? "gearbox" : "other" };
}

// Adds the units plain OBD knows to those of the scans, or marks the scanned
// one. The engine is always there; a truck's units (J1939) carry their own
// faults already.
export function addObdUnits(list: EcuInput[], faults: FaultRow[], scanned: UdsEcuRow[], kline: boolean, truck: boolean): void {
  const source = kline ? "kline" : "obd";
  if (!list.some((e) => e.kind === EcuKind.Engine)) {
    list.push({ key: "obd-engine", kind: EcuKind.Engine, name: t(VD, "Motor"), faulty: false, source });
  }
  if (truck) return;
  for (const fault of faults) {
    const { address, kind } = senderOf(fault.ecu);
    const row = address ? scanned.find((r) => r.present && r.response === Number.parseInt(address, 16)) : undefined;
    const key = row ? unitKey(row) : `obd-${address}`;
    const wanted = kind === "engine" ? EcuKind.Engine : kind === "gearbox" ? EcuKind.Gearbox : null;
    const unit = list.find((e) => e.key === key) ?? (wanted === null ? undefined : list.find((e) => e.kind === wanted));
    if (unit) unit.faulty = true;
    else if (kind === "gearbox") list.push({ key: "obd-gearbox", kind: EcuKind.Gearbox, name: t(VD, "Getriebe"), faulty: true, source });
    else list.push({ key, kind: EcuKind.Other, name: fault.ecu, faulty: true, source });
  }
}
