// "Alle Daten löschen" on the settings page. The backend deletes the files, the
// rest lies in the storage of the interface. Then the interface loads itself
// anew, as after the first installation: that way no page keeps an old value
// and writes it back.
import { call } from "../api";
import { closeGarage } from "./garage";
import { problemStore } from "./problem";

// Returns the files that could not be deleted; restart() follows once the
// user has read about them.
export async function deleteAllData(): Promise<string[]> {
  closeGarage();
  // No report is sent by itself any more, and a waiting one is not tried again.
  problemStore.set({ open: null, receiver: false });
  await call("close_adapter").catch(() => undefined);
  // The session over the KKL cable is one of its own: a basic setting of the
  // throttle would go on moving it, with nothing left on screen to end it.
  await call("close_kkl").catch(() => undefined);
  const left = await call("delete_all_data");
  localStorage.clear();
  return left;
}

export function restart(): void {
  localStorage.clear();
  location.reload();
}
