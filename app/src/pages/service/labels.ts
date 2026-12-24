// The words around the instructions: every step, button and hint as a text in
// the language of the user. The steps are a small set used by all cars, so a
// new car needs data, not new texts.
import { translator } from "../../i18n";
import type { Market, NoteId, Resets, Step } from "./guides";

const tr = translator("caruspex::ServicePage");

const NAMES: Record<string, () => string> = {
  // Buttons.
  "@trip": () => tr("Rückstelltaste des Tageskilometerzählers"),
  "@clock": () => tr("Uhrtaste (MIN oder m)"),
  "@squares": () => tr("Taste mit zwei Quadraten, je nach Auto auch mit Uhr"),
  "@ok-reset": () => tr("OK/RESET am Wischerhebel oder OK am Lenkrad"),
  "@ok-wheel": () => tr("OK am Lenkrad"),
  "@set-clr": () => tr("SET/CLR am Blinkerhebel"),
  "@tick": () => tr("Häkchentaste am Lenkrad"),
  "@display-keys": () => tr("eine der beiden Anzeigetasten des Bordcomputers"),
  "@light-lever": () => tr("Taste am Ende des Lichthebels"),
  "@wiper-lever": () => tr("Taste am Ende des Wischerhebels"),
  "@spanner": () => tr("Taste mit dem Schraubenschlüssel am Kombiinstrument"),
  "@service-key": () => tr("Taste für die Serviceanzeige am Kombiinstrument"),
  "@selector": () => tr("Wahlknopf am Kombiinstrument"),
  "@dimmer": () => tr("Knopf für die Instrumentenbeleuchtung"),
  "@select-knob": () => tr("SEL/RESET-Knopf am Kombiinstrument"),
  "@info-key": () => tr("Anzeigetaste (Display/Information), bis der Schraubenschlüssel erscheint"),
  // How to tell two dashboards apart.
  "@text-menu": () => tr("Kombiinstrument mit Textmenü"),
  "@no-text-menu": () => tr("Kombiinstrument ohne Textmenü"),
  "@analogue": () => tr("Kombiinstrument mit Zeigern"),
  "@digital": () => tr("Digitales Kombiinstrument"),
  "@screen": () => tr("Bildschirm in der Mitte"),
  "@lever": () => tr("Bedienung am Blinkerhebel"),
  "@wheel": () => tr("Bedienung am Lenkrad"),
};

export const nameText = (name: string): string => (name.startsWith("@") ? NAMES[name]!() : name);

export function stepText(step: Step): string {
  switch (step[0]) {
    case "off": return tr("Zündung ausschalten.");
    case "on": return tr("Zündung einschalten, den Motor nicht starten.");
    case "start-press": return tr("Startknopf drücken, ohne auf die Bremse zu treten. Die Zündung ist an, der Motor bleibt aus.");
    case "start-hold": return tr("Auto mit Startknopf: dafür den Knopf 2 Sekunden drücken, ohne auf die Bremse zu treten.");
    case "keep-on": return tr("Weiter halten und die Zündung einschalten, den Motor nicht starten.");
    case "keep-start": return tr("Weiter halten und den Startknopf einmal drücken, ohne auf die Bremse zu treten.");
    case "release": return tr("Loslassen.");
    case "hold-till-question": return tr("Erst loslassen, wenn die Frage nach Ölwechsel oder Inspektion erscheint.");
    case "hazard-on": return tr("Warnblinker einschalten.");
    case "hazard-off": return tr("Warnblinker ausschalten.");
    case "countdown": return tr("Die Anzeige zählt herunter. Bei \"=0\" loslassen, der Schraubenschlüssel geht aus.");
    case "stays": return tr("Fertig ist es, wenn die Strecke dauerhaft angezeigt wird und nicht mehr blinkt.");
    case "oil-next": return tr("Nach einem Ölwechsel: weiter zur Strecke bis zum Ölwechsel und dort dasselbe noch einmal.");
    case "pedals": return tr("Gaspedal und Bremspedal gleichzeitig ganz durchtreten und halten.");
    case "pedals-done": return tr("Nach etwa 25 Sekunden meldet die Anzeige, dass es fertig ist. Dann beide Pedale loslassen.");
    case "lamp": return tr("Etwa 5 Sekunden weiter halten, bis die Hauptwarnleuchte blinkt. Nach einigen Sekunden Blinken ist es fertig.");
    case "percent": return tr("Fertig ist es, wenn die Anzeige 100 % zeigt.");
    case "follow": return tr("Der Anweisung in der Anzeige folgen.");
    case "turn-right": return tr("Den Knopf nach rechts drehen.");
    case "normal": return tr("Fertig ist es, wenn wieder die normale Anzeige erscheint.");
    case "pull": return tr("Den Rückstellknopf am Kombiinstrument ziehen, nicht drücken. Eine Servicemeldung erscheint.");
    case "pull-again": return tr("Innerhalb von 5 Sekunden noch einmal ziehen, bis Strecke und Tage bis zum nächsten Ölwechsel erscheinen.");
    case "hold": return tr("Drücken und halten: %1", nameText(step[1]));
    case "within": return tr("Innerhalb von 20 Sekunden kurz drücken: %1", nameText(step[1]));
    case "menu": return tr("Im Menü öffnen: %1", nameText(step[1]));
    case "or-menu": return tr("Gibt es das in deinem Auto nicht: %1", nameText(step[1]));
    case "confirm": return tr("Die Nachfrage bestätigen mit: %1", nameText(step[1]));
    case "message": return tr("Eine Meldung erscheint. Bestätigen mit: %1", nameText(step[1]));
    case "questions": return tr("Nacheinander kommen zwei Fragen, für den Ölwechsel und für die Inspektion. Bei der passenden drücken: %1", nameText(step[1]));
    case "press": return tr("Drücken: %1", nameText(step[1]));
    case "go-to": return tr("Bis zu dieser Anzeige blättern: %1", nameText(step[1]));
    case "hold-few": return tr("Einige Sekunden halten: %1", nameText(step[1]));
    case "oil-again": return tr("Nach einem Ölwechsel alles noch einmal, aber nach den 5 Sekunden einmal kurz drücken, dann gilt es für das Öl: %1", nameText(step[1]));
    case "choose": return tr("Den passenden Punkt wählen und bestätigen mit: %1", nameText(step[1]));
    case "hold-sec": return tr("Etwa %2 s halten: %1", nameText(step[1]), step[2]);
    case "hold-min": return tr("Mindestens %2 s halten, bis die Anzeige blinkt: %1", nameText(step[1]), step[2]);
    case "hold-again": return tr("Während sie blinkt, noch einmal mindestens %2 s halten: %1", nameText(step[1]), step[2]);
    case "gas": return tr("Das Gaspedal innerhalb von %2 s %1-mal langsam ganz durchtreten.", step[1], step[2]);
  }
}

export function noteText(note: NoteId): string {
  switch (note) {
    case "fixed": return tr("Danach zählt das Auto ein festes Intervall, auch wenn es vorher flexibel gezählt hat.");
    case "battery": return tr("Soll danach die Batterie abgeklemmt werden: erst das Auto abschließen und 5 Minuten warten, sonst ist die Rückstellung verloren.");
    case "retry": return tr("Kommt die Meldung beim nächsten Start wieder, hat es nicht geklappt. Dann noch einmal von vorn.");
    case "due": return tr("Geht nur, solange eine Serviceanzeige ansteht.");
    case "audi": return tr("Stellt nur die Ölanzeige zurück. Den Serviceplan stellt laut Quelle die Werkstatt zurück.");
    case "workshop": return tr("Der Hersteller empfiehlt dafür eine Werkstatt, beschreibt die Schritte aber auch für Besitzer.");
    case "flexible": return tr("Gilt nur für Motoren mit Ölüberwachung, nicht in jedem Land.");
  }
}

export function resetsText(resets: Resets): string {
  switch (resets) {
    case "service": return tr("Serviceanzeige");
    case "oil": return tr("nur Ölwechsel");
    case "inspection": return tr("nur Inspektion");
    case "either": return tr("Ölwechsel oder Inspektion, einzeln");
    case "both": return tr("Service und Ölwechsel, jeder für sich");
  }
}

export function marketText(market: Market): string {
  switch (market) {
    case "europe": return tr("Europa");
    case "usa": return tr("USA");
    case "canada": return tr("Kanada");
    case "north-america": return tr("Nordamerika");
    case "world": return tr("international");
  }
}
