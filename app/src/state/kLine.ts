// Whether the pages for older cars (K-line) have a way to the car, and what a
// phone says instead where a KKL or K+DCAN cable is spoken of.
import { t, translator } from "../i18n";
import { isAndroid, noKLineCable } from "../lib/platform";
import { useSession } from "./session";

const tn = translator("caruspex::NoKLine");

// Basic settings write, and a KKL cable on Android only reads. TP 2.0 does
// them there while a CAN interface on the Wi-Fi is connected.
export function useBasicSettings(): boolean {
  const rawCan = useSession((s) => s.connected && s.rawCan);
  return !noKLineCable || (isAndroid && rawCan);
}

// The port choice of the K-line pages for the adapter that is connected
// (worker.rs ADAPTER_DEVICE).
export const ADAPTER_DEVICE = "adapter";

// The adapter of the connection reaches the units of older VAG cars.
export const useAdapterForOlder = (): boolean => useSession((s) => s.connected && s.olderVag);

export const adapterOnlyReadsNote = () =>
  tn("Über den verbundenen Adapter liest Caruspex hier nur. Löschen, Stellgliedtest und Grundeinstellung gehen mit einem KKL-Kabel am PC oder Mac.");
// All pages read the engine over a KKL cable, and that connection never
// writes: the pages leave out what it would refuse.
export const useOverKkl = () => useSession((s) => s.connected && s.route?.kind === "kkl");

const tu = translator("caruspex::Usability");
export const kkl = translator("caruspex::KklConnection");
export const notOverKkl = () => kkl("Über das KKL-Kabel nicht lesbar.");
export const noClearingNote = () =>
  isAndroid
    ? onlyReadsNote()
    : tu('Über das KKL-Kabel liest diese Verbindung nur. Löschen geht im Profimodus auf der Seite "%1".', t("caruspex::MainWindow", "Steuergeräte über KKL"));
export const noAdapterNote = () => tu("In einem KKL-Kabel steckt kein ELM327, hier gibt es nichts zu testen.");

// To put behind a text that names such a cable; nothing on a computer.
export const cableNote = () =>
  isAndroid
    ? ` ${tn("Am Android-Handy liest Caruspex über ein KKL-Kabel mit OTG-Adapter nur aus, und das ist noch an keinem Auto erprobt. Löschen geht am PC oder Mac, K+DCAN-Kabel für BMW gehen nur dort.")}`
    : noKLineCable
      ? ` ${tn("KKL- und K+DCAN-Kabel gehen nur mit Caruspex am PC oder Mac, nicht am Handy.")}`
      : "";

export const onlyReadsNote = () => tn("Am Handy liest Caruspex über ein KKL-Kabel nur. Löschen und Stellgliedtest gehen am PC oder Mac.");

// Why the list of ways to an older car is empty on a phone.
export const noWayOnPhone = () =>
  isAndroid
    ? tn("Ein KKL-Kabel mit einem OTG-Adapter an das Handy stecken und auf Suchen drücken. Ohne Kabel geht es bei VW, Audi, Seat und Skoda von etwa 2004 bis 2012: über ein CAN-Interface im WLAN mit dem Auto verbinden, dann steht TP 2.0 in der Liste.")
    : tn("Erst über ein CAN-Interface im WLAN mit dem Auto verbinden, dann steht TP 2.0 in der Liste. Das geht bei VW, Audi, Seat und Skoda von etwa 2004 bis 2012.");

export const throttleOnPhone = () =>
  tn("Die Grundeinstellung der Drosselklappe braucht ein KKL-Kabel und Caruspex am PC oder Mac. Am Handy bleiben die Anzeige der Klappe und der Anlernversuch ohne Tester.");

export const proHintOnPhone = (pro: boolean) =>
  pro
    ? tn("Profis sehen alles: Live-Werte, Messungen, alle Steuergeräte, Drosselklappe, Rohbefehle und Adressen.")
    : tn("Einsteiger sehen nur die Seiten für den Alltag. Live-Werte, Messungen, alle Steuergeräte, Drosselklappe, Rohbefehle und das Wissen kommen mit dem Profimodus.");
