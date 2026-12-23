// The bars of the phone above and below the page. On iOS the page reaches
// behind them (viewport-fit=cover, the --safe-* sizes in styles/theme.css)
// and only the symbols have to follow the look. On Android the app keeps the
// page out of them and paints the strips itself, in the colour given here.
import { call } from "../api";
import { isMobileApp } from "./platform";
import { appearance, isLight, onThemeChange } from "./theme";

let started = false;

// After every change of the look; the high contrast palette calls it too.
export function updateSystemBars(): void {
  if (!started) return;
  // The title bar and the bottom bar have this colour, they touch the strips.
  const color = getComputedStyle(document.documentElement).getPropertyValue("--sidebar").trim();
  void call("set_system_bars", { appearance: appearance(), light: isLight(), color }).catch(() => undefined);
}

export function startSystemBars(): void {
  if (!isMobileApp || started) return;
  started = true;
  updateSystemBars();
  onThemeChange(updateSystemBars);
}
