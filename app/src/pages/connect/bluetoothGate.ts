// Android: Bluetooth needs a permission. Whoever connects or searches is
// asked for it right then, and what they wanted goes on after the answer.
// Refused for good (Android does not ask again), the way leads through the
// settings of the app; back from there it goes on as well.
import type { BluetoothAccess } from "../../api";

export interface BluetoothSystem {
  status: () => Promise<BluetoothAccess>;
  // Shows the question of the system.
  ask: () => Promise<BluetoothAccess>;
  openSettings: () => Promise<unknown>;
}

export const bluetoothBlocked = (a: BluetoothAccess | null): boolean => !!a && a.available && a.needsPermission && !a.granted;

export function bluetoothGate(
  system: BluetoothSystem,
  // The state for the page, also right before the system asks.
  show: (access: BluetoothAccess) => void,
  // The answer was no.
  onRefused: () => void,
) {
  let turn = 0;
  // Up to Android 11 only the search needs the location, and paired adapters
  // work without: asked for once by itself, then only by its button.
  let locationAsked = false;
  // What goes on when the access was given in the settings.
  let waiting: (() => void) | null = null;
  let inSettings = false;

  return {
    // Runs `then` once Bluetooth may be used. `search`: it looks for adapters,
    // which up to Android 11 needs the location; `insist`: the button of the
    // note was pressed, so the location is asked for again.
    async run(search: boolean, then: () => void, insist = false): Promise<void> {
      const mine = ++turn;
      waiting = null;
      inSettings = false;
      try {
        let access = await system.status();
        if (mine !== turn) return;
        show(access);
        const location = !bluetoothBlocked(access) && search && access.locationNeeded && (insist || !locationAsked);
        if (bluetoothBlocked(access) || location) {
          if (location) locationAsked = true;
          access = await system.ask();
          if (mine !== turn) return;
          show(access);
          if (bluetoothBlocked(access) || access.locationNeeded) onRefused();
          if (bluetoothBlocked(access)) {
            waiting = then;
            return;
          }
        }
      } catch {
        // No answer from the system: the attempt itself says what is wrong.
        if (mine !== turn) return;
      }
      then();
    },

    // `fallback` goes on after the settings when nothing else waits.
    async openSettings(fallback: () => void): Promise<void> {
      waiting ??= fallback;
      inSettings = true;
      await system.openSettings().catch(() => {
        inSettings = false;
      });
    },

    // The app is on the screen again. Only a way through the settings goes on
    // by itself, not every return to the app.
    async back(): Promise<void> {
      const mine = turn;
      const access = await system.status().catch(() => null);
      if (!access || mine !== turn) return;
      show(access);
      const go = inSettings && !bluetoothBlocked(access) && !access.locationNeeded ? waiting : null;
      inSettings = false;
      if (!go) return;
      waiting = null;
      go();
    },

    // Another kind of adapter was chosen.
    forget(): void {
      waiting = null;
      inSettings = false;
    },
  };
}
