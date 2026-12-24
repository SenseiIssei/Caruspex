<!-- en: 03184d66 -->
# Erste Verbindung

Du brauchst das Auto, einen [Adapter](Choosing-an-adapter.md) und etwa fünf Minuten. Kein Auto zur Hand? Nimm das
[Demo-Auto](Demo-car.md).

## Schritt für Schritt

1. **Finde die Buchse.** Sie ist in Reichweite des Fahrers, meist unter dem Armaturenbrett nahe der Lenksäule. Der
   Einrichtungs-Assistent zeigt eine Zeichnung; für {{sockets}} Modellgenerationen kennt er die genaue Stelle.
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
| Bluetooth LE | Suchen und auswählen. Kein Koppeln, außer beim OBDLink CX: Er nimmt ein neues Gerät nur in den ersten fünf Minuten nach dem Einstecken an. |
| Klassisches Bluetooth | Am Computer zuerst in den Systemeinstellungen koppeln, die PIN ist meist `1234` oder `0000`. |
| WLAN | Zuerst mit dem Netzwerk des Adapters verbinden. Die meisten nutzen die Adresse `192.168.0.10` und den Port `35000`, beides ist voreingestellt. |
| ENET oder DoIP | Kabel anschließen, bis zu einer Minute auf eine automatische Adresse warten, **Netzwerkkabel** wählen und das Feld leer lassen. |
| CAN-Interface | **CAN-Interface** wählen, Gerät und 500 kbit/s aussuchen. |
| KKL-Kabel | Hat im Profimodus eigene Seiten, siehe [Ältere VW und BMW](Older-VW-and-BMW-cars.md). |

## Was nach dem Verbinden passiert

Caruspex liest die Fahrgestellnummer und sagt dir, welches Auto es ist. Wenn mehrere Modelle passen, fragt es nach. Das
Auto bekommt seinen Eintrag in der [Garage](Garage-and-backup.md), und Caruspex merkt sich Adapter, Anschluss und
Protokoll, damit es beim nächsten Mal schneller geht.

Drück dann auf der Startseite auf **Alles auslesen**. Dabei werden nacheinander das Auto, seine Fehler und jedes
Steuergerät gelesen. Es wird nur gelesen und nichts verändert. Am Ende kannst du einen Testbericht erstellen, der
Fahrgestellnummer und Kennzeichen weglässt.

## Gute nächste Schritte

- [Fehler und was zu tun ist](Faults-and-what-to-do.md)
- [Gesundheitscheck](Health-check.md)
- [Sich zurechtfinden](Finding-your-way-around.md)

## Wenn es nicht verbindet

Caruspex zeigt eine kurze Checkliste mit dem, was es schon herausgefunden hat. Die häufigsten Gründe sind eine
ausgeschaltete Zündung, ein fehlender USB-Treiber und ein anderes Programm, das den Adapter belegt. Mehr unter
[Fehlersuche](Troubleshooting.md).
