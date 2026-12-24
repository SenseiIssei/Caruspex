// What only cars with OBD over UDS send along with a code: the failure type
// (third byte) and the fault class of WWH-OBD. The core has the texts; for
// every other car the fields are missing and nothing here shows.
import type { FaultRow } from "../api";

// "P2002-64", or "P2002" as ever.
export const faultCode = (fault: Pick<FaultRow, "code" | "fullCode">): string => fault.fullCode ?? fault.code;

// One line each: the failure type, then the class with its sentence.
export function faultDetails(fault: FaultRow): string[] {
  const lines: string[] = [];
  if (fault.failureText) lines.push(fault.failureText);
  if (fault.emissionClass) lines.push(`${fault.emissionClass}: ${fault.emissionText ?? ""}`);
  return lines;
}

export function FaultClass({ fault }: { fault: FaultRow }) {
  return faultDetails(fault).map((line) => (
    <div key={line} className="subtle">
      {line}
    </div>
  ));
}
