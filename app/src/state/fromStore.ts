// Whether a store brings the updates: always on iOS, on Android when F-Droid
// installed the app. Then Caruspex neither asks about updates nor has settings
// for them. The backend does not look for them either (update::from_store).
import { call } from "../api";
import { isIos } from "../lib/platform";
import { createStore } from "../lib/store";

export const storeInstall = createStore<{ on: boolean }>({ on: isIos });

export async function askStore(): Promise<boolean> {
  if (!isIos) storeInstall.set({ on: await call("from_store").catch(() => false) });
  return storeInstall.get().on;
}
