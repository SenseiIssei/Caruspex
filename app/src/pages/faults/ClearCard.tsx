// Clearing the fault memory, below the faults: first what it does and what
// it does not, then one button. The rarer ways are folded.
import type { ReactNode } from "react";
import { Button, Card } from "../../components/ui";
import { translator } from "../../i18n";

const tr = translator("caruspex::FaultsPage");

export function ClearCard({
  onClear,
  onClearRepeatedly,
  onExport,
  children,
}: {
  // Null where the connection only reads.
  onClear: (() => void) | null;
  // Null where the car has no such way (a truck over J1939).
  onClearRepeatedly: (() => void) | null;
  onExport: (() => void) | null;
  // What this car clears only in part, and how far the clearing is.
  children?: ReactNode;
}) {
  return (
    <Card className="faults-clear" title={tr("Fehler löschen")}>
      <div>
        {tr(
          "Erst reparieren, dann löschen. Ein Fehler, dessen Ursache noch da ist, kommt nach kurzer Fahrt zurück. Direkt nach dem Löschen fällt das Auto durch die Abgasuntersuchung, bis es sich auf ein paar Fahrten wieder selbst geprüft hat.",
        )}
      </div>
      {children}
      {onClear ? (
        <div>
          <Button variant="danger" icon="trash" onClick={onClear}>
            {tr("Fehler löschen")}
          </Button>
        </div>
      ) : null}
      {onClearRepeatedly || onExport ? (
        <details className="fold">
          <summary>{tr("Weitere Möglichkeiten")}</summary>
          <div className="fold-body">
            {onClearRepeatedly ? (
              <div className="faults-way">
                <div className="subtle">
                  {tr("Bleibt ein Fehler nach der Reparatur stehen: mehrmals löschen und jedes Mal nachprüfen.")}
                </div>
                <Button onClick={onClearRepeatedly}>{tr("Hartnäckig löschen")}</Button>
              </div>
            ) : null}
            {onExport ? (
              <div className="faults-way">
                <div className="subtle">{tr("Die Liste als Tabelle, zum Beispiel für Excel.")}</div>
                <Button icon="download" onClick={onExport}>
                  {tr("Als CSV speichern")}
                </Button>
              </div>
            ) : null}
          </div>
        </details>
      ) : null}
    </Card>
  );
}
