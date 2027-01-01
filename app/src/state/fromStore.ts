// Whether a store brings the updates: on iOS the App Store, but not TestFlight,
// on Android F-Droid when that installed the app. Then Caruspex neither asks about updates nor has settings
// for them. The backend does not look for them either (update::from_store).
import { call } from "../api";
import { isIos } from "../lib/platform";
import { createStore } from "../lib/store";

export const storeInstall = createStore<{ on: boolean }>({ on: isIos });

export async function askStore(): Promise<boolean> {
  storeInstall.set({ on: await call("from_store").catch(() => isIos) });
  return storeInstall.get().on;
}
