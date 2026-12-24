// Said once at the start, when the settings file could not be read and the
// defaults took its place (settings.rs, replace_damaged).
import { call } from "../api";
import { confirm } from "../components/Modal";
import { translator } from "../i18n";

const td = translator("caruspex::DeleteData");

export async function tellDamagedSettings(): Promise<void> {
  const file = await call("settings_damaged").catch(() => null);
  if (!file) return;
  const read = await confirm({
    title: td("Die gespeicherten Einstellungen waren beschädigt"),
    text: (
      <>
        <p>{td("Caruspex konnte sie nicht lesen und benutzt jetzt die Vorgaben. Bitte sieh die Einstellungen einmal durch, zum Beispiel Sprache und Ansicht.")}</p>
        <p>{td("Die alte Datei ist noch da:")}</p>
        <p className="mono small selectable ltr">{file}</p>
      </>
    ),
    confirm: td("Verstanden"),
    icon: "alert",
  });
  // Closed without the button, or pushed aside: told again at the next start.
  if (read) await call("settings_damaged_seen").catch(() => undefined);
}
