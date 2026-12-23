// The faults of the car: the OBD fault memory first, then what the scan
// found in the other control units. Every count and the rating use this one
// list, so a fault of the airbag never stands beside "no fault stored".
import { useMemo } from "react";
import type { FaultRow } from "../api";
import { unitFaults } from "../lib/unitFaults";
import { useSession, type SessionState } from "./session";

export function allFaults(s: Pick<SessionState, "faults" | "udsEcus" | "udsOtherBuses">): FaultRow[] {
  if (s.udsEcus.length === 0 && s.udsOtherBuses.length === 0) return s.faults;
  const others = unitFaults(s.faults, [...s.udsOtherBuses, ...s.udsEcus]);
  return others.length === 0 ? s.faults : [...s.faults, ...others];
}

export function useAllFaults(): FaultRow[] {
  const faults = useSession((s) => s.faults);
  const udsEcus = useSession((s) => s.udsEcus);
  const udsOtherBuses = useSession((s) => s.udsOtherBuses);
  return useMemo(() => allFaults({ faults, udsEcus, udsOtherBuses }), [faults, udsEcus, udsOtherBuses]);
}
