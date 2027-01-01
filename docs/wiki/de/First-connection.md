<!-- en: 3b5147e8 -->
# Erste Verbindung

Du brauchst das Auto, einen [Adapter](Choosing-an-adapter.md) und etwa fünf Minuten. Kein Auto zur Hand? Nimm das
[Demo-Auto](Demo-car.md).

## Schritt für Schritt

1. **Finde die Buchse.** Sie ist in Reichweite des Fahrers, meist unter dem Armaturenbrett nahe der Lenksäule. Der
   Einrichtungs-Assistent zeigt eine Zeichnung; für {{sockets}} Modellgenerationen kennt er die genaue Stelle. Die Zeichnung zeigt
   immer ein Auto mit dem Lenkrad links. Ist es bei dir rechts, such auf dieser Seite.
2. **Steck den Adapter ein.**
3. **Schalte die Zündung ein.** Der Motor darf laufen, muss aber nicht.
4. Öffne in Caruspex **Verbinden** und drück auf **Adapter suchen**. Caruspex listet auf, was es an USB und Bluetooth
   gefunden hat.
5. **Klick deinen Adapter an.** Caruspex probiert die Protokolle des Autos nacheinander durch.

<img src="../screenshot-connect.png" alt="Die Seite Verbinden" width="700">

Beim allerersten Start führt dich ein Assistent durch dieselben Schritte. Jeder Schritt lässt sich überspringen, und der
Assistent kann aus den Einstellungen und von der Seite Verbinden wieder geöffnet werden.

## Nach Art des Adapters

| Adapter | Was zu tun ist |
|---|---|
| USB | In den Computer stecken; den Anschluss auf automatisch lassen. |
| Bluetooth LE | Suchen und auswählen. Kein Koppeln, mit zwei Ausnahmen: Der OBDLink CX nimmt ein neues Gerät nur in den ersten fünf Minuten nach dem Einstecken an, und der [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) fragt nach sechs Ziffern. |
| Klassisches Bluetooth | Am Computer zuerst in den Systemeinstellungen koppeln, die PIN ist meist `1234` oder `0000`. Auf dem iPhone geht das nur mit dem OBDLink MX+, siehe [Handys und Tablets](Phones-and-tablets.md#iphone-and-ipad). |
| WLAN | Zuerst mit dem Netzwerk des Adapters verbinden. Die meisten nutzen die Adresse `192.168.0.10` und den Port `35000`, beides ist voreingestellt. Lass es so stehen, dann probiert Caruspex auch andere bekannte Adressen in diesem Netzwerk. |
| ENET oder DoIP | Kabel anschließen, bis zu einer Minute auf eine automatische Adresse warten, **Netzwerkkabel** wählen und das Feld leer lassen. |
| ENET mit eigenem WLAN | Mit seinem Netzwerk verbinden. Am Handy **ENET über WLAN** wählen, am Computer **Netzwerkkabel**. Auf dem iPhone die Adresse des Autos eintippen. |
| CAN-Interface | **CAN-Interface** wählen, Gerät und 500 kbit/s aussuchen. [Manche Sticks](Adapters-and-systems.md#can-sticks-listen-first) hören erst zu und nehmen die Bitrate des Autos. |
| CAN-Interface mit WLAN | Mit seinem Netzwerk verbinden, **CAN-Interface über WLAN** wählen und die Adresse prüfen. Die meisten nutzen `192.168.4.1:23`. |
| KKL-Kabel | Hat im Profimodus eigene Seiten, siehe [Ältere VW und BMW](Older-VW-and-BMW-cars.md). |

Kennt Caruspex den Namen eines Bluetooth-Geräts nicht, fragt es, ob das dein OBD-Adapter ist. Sag nur Ja, wenn es wirklich der in
der Buchse ist. In der Liste können auch Lampen und Drucker aus der Nähe stehen.

## Was nach dem Verbinden passiert

Caruspex liest die Fahrgestellnummer und sagt dir, welches Auto es ist. Wenn mehrere Modelle passen, fragt es nach. Das
Auto bekommt seinen Eintrag in der [Garage](Garage-and-backup.md), auch
[ohne Fahrgestellnummer](Garage-and-backup.md#cars-without-a-vin), und Caruspex merkt sich Adapter, Anschluss und Protokoll,
damit es beim nächsten Mal schneller geht.

Drück dann auf der Startseite auf **Alles auslesen**. Dabei werden nacheinander das Auto, seine Fehler und jedes
Steuergerät gelesen. Es wird nur gelesen und nichts verändert. Bekommt ein Schritt keine Antwort, geht es nach einer Weile mit
dem nächsten weiter. Am Ende kannst du einen Testbericht erstellen, der Fahrgestellnummer und Kennzeichen weglässt.

## Gute nächste Schritte

- [Fehler und was zu tun ist](Faults-and-what-to-do.md)
- [Gesundheitscheck](Health-check.md)
- [Sich zurechtfinden](Finding-your-way-around.md)

## Wenn es nicht verbindet

Caruspex zeigt eine kurze Checkliste mit dem, was es schon herausgefunden hat. Die häufigsten Gründe sind eine
ausgeschaltete Zündung, ein fehlender USB-Treiber und ein anderes Programm, das den Adapter belegt. Mehr unter
[Fehlersuche](Troubleshooting.md).
