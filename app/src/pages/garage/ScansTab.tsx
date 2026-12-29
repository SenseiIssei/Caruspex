// The scans tab: every scan of all control units the garage kept, and what
// changed between two of them, for before and after the workshop or two
// viewings of a used car.
import { carValue } from "../../state/carAccess";
import { useState } from "react";
import type { GarageCar } from "../../api";
import { FindingRow } from "../../components/Tiles";
import { Select } from "../../components/ui";
import { translator } from "../../i18n";
import { compareScans, scanCodes, type CodeChange, type UnitChange } from "../../state/scans";
import { shortDateTime } from "./shared";

const tr = translator("caruspex::GaragePage");

const codeLine = (label: string, c: CodeChange) => `${label}: ${c.code} ${c.text}`.trimEnd();

function changeLines(change: UnitChange): string[] {
  if (change.only) return [change.only === "later" ? tr("Nur im späteren Suchlauf gefunden.") : tr("Nur im früheren Suchlauf gefunden.")];
  const lines = change.added.map((c) => codeLine(tr("Neu"), c));
  for (const c of change.gone) lines.push(codeLine(c.kept ? tr("Nur noch im Verlauf") : tr("Nicht mehr da"), c));
  if (change.partNumber) lines.push(tr("Andere Teilenummer: %1, vorher %2", change.partNumber.to, change.partNumber.from));
  if (change.software) lines.push(tr("Andere Software: %1, vorher %2", change.software.to, change.software.from));
  if (change.unread) lines.push(tr("Der Fehlerspeicher war nur in einem der beiden Suchläufe lesbar."));
  return lines;
}

export function ScansTab({ car }: { car: GarageCar }) {
  const scans = carValue("Scans", car) ?? [];
  // Picked by time, so a new scan does not move the choice; without one the
  // last two are compared.
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  if (scans.length === 0) {
    return (
      <div className="garage-tab">
        <FindingRow
          icon="cpu"
          tint="var(--info)"
          title={tr("Noch kein Suchlauf gespeichert")}
          text={tr("Jeder vollständige Suchlauf aller Steuergeräte landet hier, mit Software-Ständen und Fehlercodes. Ab dem zweiten zeigt Caruspex, was sich geändert hat.")}
        />
      </div>
    );
  }
  const later = scans.find((s) => s.when === to) ?? scans[scans.length - 1]!;
  const earlier = scans.find((s) => s.when === from && s.when < later.when) ?? scans.filter((s) => s.when < later.when).pop();
  const label = (when: string) => ({ value: when, label: shortDateTime(when) });
  const changes = earlier ? compareScans(earlier, later) : [];
  return (
    <div className="garage-tab">
      {scans.length > 1 ? (
        <div className="garage-bar">
          <span className="hint">{tr("Vorher:")}</span>
          {earlier ? (
            <>
              <Select aria-label={tr("Vorher:")} value={earlier.when} options={scans.filter((s) => s.when < later.when).map((s) => label(s.when))} onChange={setFrom} />
              <span className="hint">{tr("Nachher:")}</span>
            </>
          ) : null}
          <Select aria-label={tr("Nachher:")} value={later.when} options={scans.map((s) => label(s.when))} onChange={setTo} />
        </div>
      ) : null}
      <div className="garage-rows">
        {earlier && changes.length === 0 ? (
          <FindingRow icon="check-circle" tint="var(--good)" title={tr("Kein Unterschied zwischen den beiden Suchläufen")} />
        ) : null}
        {changes.map((c) => (
          <FindingRow
            key={c.id}
            icon={c.added.length > 0 ? "alert" : c.gone.length > 0 ? "check-circle" : "info"}
            tint={c.added.length > 0 ? "var(--bad)" : c.gone.length > 0 ? "var(--good)" : "var(--info)"}
            title={c.name}
            text={<span className="wrap">{changeLines(c).join("\n")}</span>}
          />
        ))}
      </div>
      <h3 className="section-title">{tr("Suchlauf vom %1", shortDateTime(later.when))}</h3>
      <div className="hint">{tr("%1 Steuergeräte, %2 Fehlercodes", later.units.length, scanCodes(later))}</div>
      <div className="garage-rows">
        {later.units.map((u) => (
          <FindingRow
            key={u.id}
            icon="cpu"
            tint={u.codes.length > 0 ? "var(--bad)" : u.read ? "var(--good)" : "var(--info)"}
            title={u.name}
            text={<span className="wrap">{u.codes.map((code, i) => `${code} ${u.texts[i] ?? ""}`.trimEnd()).join("\n")}</span>}
            meta={[u.partNumber, u.software].filter(Boolean).join(" · ") || undefined}
          />
        ))}
      </div>
    </div>
  );
}
