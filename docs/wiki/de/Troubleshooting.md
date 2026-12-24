<!-- en: 0c72e126 -->
# Fehlersuche

Probier zuerst das [Demo-Auto](Demo-car.md). Wenn es geht, ist Caruspex in Ordnung, und das Problem liegt zwischen Computer
und Auto.

## Die kurze Checkliste

1. Ist die Zündung **an**? Sonst schlafen die meisten Steuergeräte.
2. Steckt der Adapter ganz drin? Leuchtet sein Lämpchen?
3. Benutzt ein anderes Diagnoseprogramm oder eine Handy-App den Adapter? Schließ es.
4. Zieh den Adapter ab, warte zehn Sekunden, steck ihn wieder ein.
5. Probier die andere Reihenfolge der Protokolle in den [Einstellungen](Settings.md#connection-and-measuring).

## Der Adapter wird nicht gefunden

### Es erscheint kein Anschluss

- Manche Kabel laden nur. Probier ein anderes.
- Windows: Öffne den Geräte-Manager. Unter **Anschlüsse (COM & LPT)** sollte der Adapter erscheinen. Steht er unter
  *Andere Geräte*, fehlt der Treiber. FTDI und CH340 kommen meist von selbst; für CP210x und PL2303 hol ihn beim Hersteller
  des Chips.
- Linux: Dein Benutzer muss in der Gruppe `dialout` sein, siehe [Installation](Installation.md#linux).

### Bluetooth

- Bluetooth-LE-Adapter werden nicht im System gekoppelt, sondern nur in Caruspex gesucht.
- Klassische Adapter werden zuerst im System gekoppelt, die PIN ist meist `1234` oder `0000`.
- Ein Adapter spricht nur mit einem Gerät. Schalte Bluetooth an dem Handy aus, das ihn vorher benutzt hat.
- iPhone: Klassisches Bluetooth, und damit der OBDLink MX+ und LX, kann nicht funktionieren, siehe
  [Handys und Tablets](Phones-and-tablets.md#iphone-and-ipad).

### WLAN

- Verbinde dich zuerst mit dem Netz des Adapters. „Kein Internet“ ist dort normal.
- Die meisten nutzen `192.168.0.10:35000`, manche `192.168.4.1:35000`.
- iPhone: Erlaube den Zugriff auf das lokale Netzwerk. Android: Bleib im Netz, obwohl es kein Internet hat.

## Der Adapter antwortet, das Auto nicht

- Zündung an? Dann starte einmal den Motor: Manche Autos antworten nur dann.
- Ist es überhaupt ein Auto mit OBD-II? Siehe [Fahrzeuge und Abdeckung](Vehicles-and-coverage.md).
- Einem Nachbau kann das Protokoll deines Autos fehlen. Die Seite **Adapter** im Profimodus testet das.
- VW, Audi, Seat und Skoda vor etwa 2004 brauchen oft ein [KKL-Kabel](Older-VW-and-BMW-cars.md).
- Ist die Sicherung der Diagnosebuchse oder des Zigarettenanzünders durch? Dann hat der Adapter auch kein Licht.

## Die Verbindung bricht ab

- USB: kein Hub, ein anderes Kabel. Bluetooth und WLAN: den Computer näher heranbringen.
- Erhöhe bei einem langsamen Nachbau **Geduld mit dem Adapter** in den Einstellungen.
- Wenn die Zündung ausgeht, beenden viele Autos das Gespräch. Das ist normal.

## Ein Netzwerkkabel findet nichts

- Warte nach dem Einstecken bis zu einer Minute, bis der Computer eine Adresse hat, die mit `169.254` beginnt.
- Eine Firewall kann die Suche blockieren. Tipp die Adresse des Autos ein oder erlaube Caruspex im lokalen Netzwerk.

## Live-Werte sind langsam oder fehlen

- Hake weniger Werte an. Autos an der K-Leitung schaffen nur wenige pro Sekunde.
- Das Auto entscheidet, welche Werte es herausgibt. Was nicht in der Liste steht, bietet es nicht an.

## Das System lehnt den Start ab

Windows und macOS warnen, weil die Pakete kein bezahltes Zertifikat haben. Was du anklicken musst, steht unter
[Installation](Installation.md#windows).

## Nichts hilft

Mach einen Mitschnitt und [melde das Problem](Reporting-a-problem.md).
