// A labelled row of a garage form, used by the garage dialogs and by the
// vehicle identification prompt, which is there from the start.
import { useId, type ReactNode } from "react";
import { FieldLabel } from "../../components/ui";

export function FormRow({ label, children }: { label: ReactNode; children: ReactNode }) {
  const id = useId();
  return (
    <FieldLabel.Provider value={id}>
      <div className="form-label" id={id}>
        {label}
      </div>
      <div className="garage-form-control">{children}</div>
    </FieldLabel.Provider>
  );
}

// Shown when a car has no VIN and no fingerprint, so it cannot be recognised
// again from what the vehicle answers.
export const UNCONFIRMABLE_TEXT =
  "Caruspex erkennt dieses Auto nicht von selbst wieder, denn es meldet keine Fahrgestellnummer. Lass am besten immer denselben Adapter darin stecken und ordne ihn dem Auto fest zu. Geht er kaputt, kannst du ihn später durch einen anderen ersetzen.";
