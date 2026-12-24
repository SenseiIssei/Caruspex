// Whether the pages for older cars (K-line) have a way to the car, and what a
// phone says instead where a KKL or K+DCAN cable is spoken of.
import { translator } from "../i18n";
import { isAndroid, noKLineCable } from "../lib/platform";
import { useSession } from "./session";

const tn = translator("caruspex::NoKLine");

// A phone has no K-line cable. On Android older VW, Audi, Seat and Skoda
// still answer over TP 2.0 while a CAN interface on the Wi-Fi is connected.
export function useKLinePages(): boolean {
  const rawCan = useSession((s) => s.connected && s.rawCan);
  return !noKLineCable || (isAndroid && rawCan);
}

// To put behind a text that names such a cable; nothing on a computer.
export const cableNote = () => (noKLineCable ? ` ${tn("KKL- und K+DCAN-Kabel gehen nur mit Caruspex am PC oder Mac, nicht am Handy.")}` : "");

// Why the list of ways to an older car is empty on a phone.
export const noWayOnPhone = () =>
  tn("Erst über ein CAN-Interface im WLAN mit dem Auto verbinden, dann steht TP 2.0 in der Liste. Das geht bei VW, Audi, Seat und Skoda von etwa 2004 bis 2012.");

export const throttleOnPhone = () =>
  tn("Die Grundeinstellung der Drosselklappe braucht ein KKL-Kabel und Caruspex am PC oder Mac. Am Handy bleiben die Anzeige der Klappe und der Anlernversuch ohne Tester.");

export const proHintOnPhone = (pro: boolean) =>
  pro
    ? tn("Profis sehen alles: Live-Werte, Messungen, alle Steuergeräte, Drosselklappe, Rohbefehle und Adressen.")
    : tn("Einsteiger sehen nur die Seiten für den Alltag. Live-Werte, Messungen, alle Steuergeräte, Drosselklappe, Rohbefehle und das Wissen kommen mit dem Profimodus.");
