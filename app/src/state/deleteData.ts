// "Alle Daten löschen" on the settings page. The backend deletes the files, the
// rest lies in the storage of the interface. Then the interface loads itself
// anew, as after the first installation: that way no page keeps an old value
// and writes it back.
import { call } from "../api";
import { closeGarage } from "./garage";

// Returns the files that could not be deleted; restart() follows once the
// user has read about them.
export async function deleteAllData(): Promise<string[]> {
  closeGarage();
  await call("close_adapter").catch(() => undefined);
  const left = await call("delete_all_data");
  localStorage.clear();
  return left;
}

export function restart(): void {
  localStorage.clear();
  location.reload();
}
