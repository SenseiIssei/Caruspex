// Under a fault in a list: where it sits, what it can be and what to look at
// first. The page for single faults shows the same with more room.
import { useEffect, useState } from "react";
import { CarZone, type FaultUnit } from "../api";
import { translator } from "../i18n";
import { faultHelp, type FaultHelp } from "../lib/faultHelp";

const tr = translator("caruspex::FaultCauses");
const tf = translator("caruspex::FaultsPage");

export function FaultCauses({ help }: { help: FaultHelp | undefined }) {
  if (!help) return null;
  const { info, where } = help;
  return (
    <div className="fault-causes">
      {where.part ? (
        <div>
          <span className="strong">{tr("Betroffenes Teil")}: </span>
          {where.part.name}
        </div>
      ) : null}
      {where.zone !== CarZone.Unknown ? <div>{tf("Wo nachsehen: %1. %2", where.name, where.hint)}</div> : null}
      {info.causes.length > 0 ? (
        <>
          <div className="strong">{tr("Was es sein kann")}</div>
          <ul>
            {info.causes.map((cause) => (
              <li key={cause}>{cause}</li>
            ))}
          </ul>
        </>
      ) : null}
      {info.checks.length > 0 ? (
        <div>
          <span className="strong">{tf("Selbst nachsehen")}: </span>
          {info.checks[0]}
        </div>
      ) : null}
    </div>
  );
}

// The same for a page that has only the code.
export function CodeCauses({ code, brand, kind, vagAddress }: { code: string; brand: string } & FaultUnit) {
  const [help, setHelp] = useState<FaultHelp>();
  useEffect(() => {
    let stale = false;
    void faultHelp(code, brand, vagAddress === undefined ? { kind } : { kind, vagAddress }).then((found) => {
      if (!stale) setHelp(found);
    });
    return () => {
      stale = true;
    };
  }, [code, brand, kind, vagAddress]);
  return <FaultCauses help={help} />;
}

// These causes hold for every short circuit or silent unit, not for this code.
export const kindNote = (): string => tr("Das sind die üblichen Ursachen für diese Art von Fehler, nicht für genau diesen Code.");
