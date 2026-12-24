// What only cars with OBD over UDS send along with a code: the failure type
// (third byte) and the fault class of WWH-OBD. For every other car the fields
// are missing, so the code stays as ever and there are no details.
import type { FaultRow } from "../api";
import { translator } from "../i18n";

const tr = translator("caruspex::FaultDetails");

// "P2002-64", or "P2002" as ever.
export const faultCode = (fault: Pick<FaultRow, "code" | "fullCode">): string => fault.fullCode ?? fault.code;

export function faultDetails(fault: FaultRow): { name: string; value: string }[] {
  const rows: { name: string; value: string }[] = [];
  if (fault.failureText) rows.push({ name: tr("Fehlerart"), value: fault.failureText });
  if (fault.emissionClass) {
    rows.push({ name: tr("Fehlerklasse"), value: `${fault.emissionClass}. ${fault.emissionText ?? ""}`.trim() });
  }
  return rows;
}
