// One page alone on the screen: the title bar, the menu and the bar at the
// bottom make room (html.full-screen in shell.css), and on a computer the
// window fills the monitor. The screen stays on meanwhile, where the system
// lets a page ask for that. Escape leaves it; going back is up to the page.
import { insideTauri } from "../api";
import { isMobileApp } from "./platform";

async function fillMonitor(on: boolean): Promise<void> {
  if (!insideTauri || isMobileApp) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().setFullscreen(on);
}

// The system takes the lock back whenever the window is hidden, so it is
// asked for again when the window returns.
function keepScreenOn(): () => void {
  let lock: WakeLockSentinel | null = null;
  let over = false;
  const ask = async () => {
    if (over || document.visibilityState !== "visible" || !("wakeLock" in navigator)) return;
    try {
      const got = await navigator.wakeLock.request("screen");
      if (over) void got.release();
      else lock = got;
    } catch {
      // Not allowed here: the screen follows the settings of the system.
    }
  };
  document.addEventListener("visibilitychange", ask);
  void ask();
  return () => {
    over = true;
    document.removeEventListener("visibilitychange", ask);
    void lock?.release();
  };
}

/** Fills the screen until the result is called. `leave`: Escape was pressed. */
export function fillScreen(leave: () => void): () => void {
  const key = (e: KeyboardEvent) => {
    // A dialog on top takes the key for itself.
    if (e.key === "Escape" && !document.querySelector('[role="dialog"][aria-modal]')) leave();
  };
  const root = document.documentElement.classList;
  root.add("full-screen");
  window.addEventListener("keydown", key);
  const release = keepScreenOn();
  void fillMonitor(true);
  return () => {
    root.remove("full-screen");
    window.removeEventListener("keydown", key);
    release();
    void fillMonitor(false);
  };
}
