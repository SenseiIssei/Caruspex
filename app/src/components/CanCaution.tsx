// Shown before CAN is tried on a car nobody has named yet: next to "CAN
// first" in the settings and on the connection page.
import { translator } from "../i18n";

const tr = translator("caruspex::ConnectPage");

export function CanCaution() {
  return (
    <div className="hint">
      {tr(
        "Toyota 4Runner von 2003 oder 2004: bitte zuerst das Modell wählen. Schon ein Versuch über CAN kann seine Stabilitätskontrolle (VSC) verstellen.",
      )}
    </div>
  );
}
