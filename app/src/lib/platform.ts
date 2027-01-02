// Where the interface runs, and the phone layout. The Android and iOS apps
// are this page in the system's WebView; its user agent says so before any
// command has answered. The phone layout follows the width only, so a narrow
// desktop window shows it too.
import { useEffect, useState } from "react";

export const isAndroid: boolean = typeof navigator !== "undefined" && /Android/i.test(navigator.userAgent);

// An iPad calls itself a Mac, but no Mac has a touch screen.
export const isIos: boolean =
  typeof navigator !== "undefined" &&
  (/iPhone|iPad|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1));

// The app on a phone or tablet: no window frame, no COM ports.
export const isMobileApp: boolean = isAndroid || isIos;

export const isMac: boolean = !isIos && typeof navigator !== "undefined" && /Macintosh/.test(navigator.userAgent);

// K+DCAN cables for BMW work on no phone: iOS lets no app near a USB cable,
// and on Android Caruspex does not drive them yet. A KKL cable for VW, Audi,
// Seat and Skoda does work there, for reading only (worker/kkl.rs).
export const noKLineCable: boolean = isMobileApp;
export const noKklCable: boolean = isIos;
export const kklOnlyReads: boolean = isAndroid;

// Windows and macOS open a page of their settings by its address; on Linux
// every desktop has its own, and phones are described in words.
export const hasSettingsPages: boolean = !isMobileApp && typeof navigator !== "undefined" && /Windows NT|Macintosh/.test(navigator.userAgent);

// Up to this width the sidebar becomes a menu that slides in.
export const PHONE_QUERY = "(max-width: 640px)";

function phoneNow(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia(PHONE_QUERY).matches;
}

export function usePhoneLayout(): boolean {
  const [phone, setPhone] = useState(phoneNow);
  useEffect(() => {
    if (typeof window.matchMedia !== "function") return;
    const query = window.matchMedia(PHONE_QUERY);
    const update = () => setPhone(query.matches);
    update();
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, []);
  return phone;
}
