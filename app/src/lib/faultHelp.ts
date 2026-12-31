// What a fault is, where it sits and what it can be: one question to the
// core, asked the same way by every page that shows faults.
import { call, CarZone } from "../api";
import { findCar } from "../state/garage";
import { session } from "../state/session";
import type { DtcInfo, FaultRow, FaultUnit, UdsDtcRow, ZoneInfo } from "../api";

export interface FaultHelp {
  info: DtcInfo;
  where: ZoneInfo;
}

// With the failure type behind it ("B1234-13") where the unit sent one: it
// says how the part failed.
export const codeForHelp = (fault: Pick<FaultRow | UdsDtcRow, "code" | "fullCode">): string => fault.fullCode || fault.code;

// What the engine itself told, else what the owner entered for the car.
function isDiesel(): boolean {
  const s = session.get();
  return s.status?.diesel || findCar(s.carId || s.vin)?.engineFuel === 2;
}

// A failed lookup still gives a usable entry, the way an unknown code does.
export async function faultHelp(code: string, brand: string, from?: FaultUnit): Promise<FaultHelp> {
  // A five digit number without a unit is one the engine told over the KKL
  // cable: only that connection reads the fault memory of a single unit.
  const unit = from ?? (/^\d{5}(-|$)/.test(code) ? { kind: 0, vagAddress: 1 } : undefined);
  const [info, where] = await Promise.all([
    call("lookup_dtc", { code, brand, unit, diesel: isDiesel() }).catch(() => null),
    call("locate_dtc", { code, brand, unit }).catch(() => null),
  ]);
  return {
    info: info ?? {
      code,
      text: "",
      severity: 2,
      severityLabel: "",
      system: 0,
      systemName: "",
      advice: "",
      causes: [],
      checks: [],
      costClass: 0,
      costLabel: "",
      costHint: "",
      manufacturerSpecific: false,
      known: false,
      sourceNote: "",
      hasDetails: false,
      fromKind: false,
      throttleRelated: false,
      family: "",
      familyLabel: "",
    },
    where: where ?? { zone: CarZone.Unknown, name: "", hint: "", part: null },
  };
}
