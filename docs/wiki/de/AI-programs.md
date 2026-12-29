<!-- en: 92619711 -->
# KI-Programme

Ein KI-Programm auf deinem Computer kann das Auto über Caruspex auslesen. Du fragst in deinen eigenen Worten, zum Beispiel „Was
hat mein Auto?“, die KI sucht die passende Abfrage aus, und Caruspex liest. Das geht mit jedem Programm, das das *Model Context
Protocol* (MCP) spricht.

**Bisher ist das nur mit dem Demo-Auto, mit Mitschnitten und mit nachgebauten Adaptern geprüft, nicht an einem echten Auto.**

## Bevor du anfängst

- **Die Antworten gehen an die KI, die du gewählt hast**, bei den meisten Programmen an die Server ihres Herstellers. Deshalb ist
  die Fahrgestellnummer gekürzt, und Seriennummern fehlen. Die Garage wird nie gelesen.
- **Nur bei geparktem Auto**, nie während der Fahrt.
- **Eine KI kann sich irren.** Caruspex sagt, was gemessen wurde. Was die KI daraus macht, ist ihre Sache. Ein Fehlercode nennt
  einen Stromkreis, nicht das Teil, das du kaufen musst.

## Einrichten

1. Du brauchst das [Kommandozeilenwerkzeug](Command-line.md) `caruspex_cli`. Der Windows-Installer bringt es mit.
2. Trag es in deinem KI-Programm als lokalen Server ein: den vollen Pfad von `caruspex_cli` als Befehl und `mcp` als Argument.
   Den genauen Eintrag für jedes Programm findest du in [docs/mcp.md](../mcp.md#setting-it-up) (Englisch).
3. Probier es ohne Auto aus: Bitte die KI, sich mit dem Demo-Auto zu verbinden.

Das KI-Programm startet Caruspex von selbst und beendet es wieder. Ein Netzwerkport wird nicht geöffnet.

## Was die KI kann

| Sie kann | Auto nötig |
|---|---|
| einen Fehlercode erklären, ein Modell und seine Buchse finden, die Adapter auflisten | nein |
| Fehler, Live-Werte, Bereitschaft, Steuergeräte und den Gesundheitscheck lesen | ja |
| Fehler von Motor und Getriebe löschen, nur wenn du es beim Start erlaubt hast | ja |

Es gibt kein Codieren, keine Stellglieddiagnose und keine von Hand getippten Befehle. Diese Werkzeuge gibt es dort nicht.

## Bei der App mitlesen lassen

Ist Caruspex offen und verbunden, kann die KI diese Verbindung mitbenutzen, auch mit Bluetooth-LE-Adaptern, die sie selbst nicht
öffnen kann. Einschalten kannst du das in den [Einstellungen](Settings.md) unter **KI liest mit**. Es endet, wenn du Caruspex
schließt.

- Die KI kann dort nur lesen. Löschen geht auf diesem Weg nicht.
- Was du anklickst, geht vor. Du kannst Caruspex minimieren oder in einem anderen Fenster arbeiten, die KI liest weiter.
- Bei einem Auto ohne Fahrgestellnummer gilt das Modell, das du in Caruspex gewählt hast, auch für die KI.
- Die Titelleiste zeigt, dass es an ist und was gerade gelesen wird. **Was die KI gelesen hat** listet die letzten Abfragen auf.

## Das Löschen erlauben

Ohne das Argument `--allow-clear` und einen Ordner kann die KI nichts löschen. Damit speichert Caruspex die Codes zuerst in
diesem Ordner. Dann zeigt dein KI-Programm eine Frage von Caruspex, in der die Codes stehen. Nur dein Ja dort zählt, und nur
einmal. Lies vorher, [was das Löschen bewirkt](Faults-and-what-to-do.md#clearing-faults).

## Gut zu wissen

- Ein Adapter bedient nur ein Programm auf einmal. Trenn zuerst die App, oder lass die KI mitlesen.
- Ein WLAN-Adapter mit einer anderen Adresse als `192.168.0.10:35000` muss mit `--wifi` erlaubt werden.
- **Toyota 4Runner von 2003 und 2004:** Füge `--no-can` hinzu, siehe
  [Protokolle](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Alle Argumente und Hilfe bei Problemen stehen in [docs/mcp.md](../mcp.md) (Englisch).
