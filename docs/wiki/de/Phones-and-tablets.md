<!-- en: bf9a6848 -->
# Handys und Tablets

Die Handy-App ist dasselbe Programm wie am Computer, mit einem Aufbau für kleine Bildschirme. Die Android-App hat schon ein paar
echte Autos über Bluetooth gelesen, siehe [Getestete Autos](Tested-cars.md). Die iPhone-App hat sich bisher mit **einem echten
Auto** verbunden, über Bluetooth LE. Deshalb hilft jeder Bericht.

## Android

Braucht Android 8 oder neuer auf einem 64-Bit-ARM-Gerät. Installiere die App wie unter
[Installation](Installation.md#android) beschrieben.

| Geht | Geht nicht |
|---|---|
| WLAN, klassisches Bluetooth, Bluetooth LE | CAN-Interfaces an der USB-Buchse |
| USB-Adapter an einem OTG-Kabel (FTDI, CH340, CP210x, PL2303) | Netzwerkkabel (ENET, DoIP) |
| KKL-Kabel an einem OTG-Adapter, nur zum Auslesen (neu in 0.36, noch an keinem Auto erprobt) | K+DCAN-Kabel für BMW |
| CAN-Interfaces (SLCAN, GVRET) und ENET-Adapter mit eigenem WLAN | Messen im Hintergrund, mit zwei Ausnahmen, siehe unten |
| Demo-Auto und Mitschnitte | |

- **Berechtigung**: Android 12 und neuer fragen nach Zugriff auf *Geräte in der Nähe*. Ohne ihn ist kein Bluetooth-Adapter
  erreichbar. Wenn du abgelehnt hast, erlaube ihn in den Android-Einstellungen der App.
- **Standort**: Bis Android 11 zeigt das System neue Bluetooth-Geräte nur an, wenn die App den Standort nutzen darf und der
  Standort eingeschaltet ist. Caruspex liest nicht aus, wo du bist. Bereits gekoppelte Adapter gehen auch ohne.
- **WLAN-Adapter** haben kein Internet. Wenn Android fragt, ob du verbunden bleiben willst, sag Ja.
- **Im Hintergrund**: Ein gestarteter [Bordcomputer](Live-values.md#more-measuring-pages) und die
  [Kalibrierung](Garage-and-backup.md#calibration) laufen weiter, wenn du die App wechselst oder den Bildschirm ausschaltest. Eine
  stille Benachrichtigung zeigt das an. Alle anderen Seiten halten an. **Im Hintergrund weiterlaufen** in den Einstellungen
  schaltet es ab.
- **Dateien**: Mitschnitte und Protokolle liegen im eigenen Dokumentenordner der App. Berichte sind HTML-Seiten.
- **Updates**: Die App zeigt, dass es eine neue Version gibt, und der Browser lädt die APK; zum Installieren öffnen.

CAN-Interfaces und ENET über WLAN sind bisher nur mit nachgebauten Geräten geprüft, bei Android und beim iPhone.

## iPhone und iPad

Die App ist über [TestFlight](https://testflight.apple.com/join/R3R5avF2) im Test und **noch nicht im App Store**.

| Geht | Geht nicht |
|---|---|
| Bluetooth-LE-Adapter, zum Beispiel Vgate iCar Pro BLE, vLinker mit LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (dieser ist an einem Auto bestätigt) | klassisches Bluetooth: billige Stecker mit PIN, **OBDLink LX** |
| WLAN-Adapter | USB-, KKL- und Netzwerkkabel, CAN-Interfaces mit Kabel |
| CAN-Interfaces (SLCAN, GVRET) und ENET-Adapter mit eigenem WLAN | |
| Demo-Auto und Mitschnitte | |
| OBDLink MX+, noch nicht mit einem echten ausprobiert, siehe unten | |

- iOS fragt einmal nach **Bluetooth** und einmal nach dem **lokalen Netzwerk**. Je nach Adapter wird beides gebraucht.
- **ENET über WLAN**: Tippe die Adresse des Autos ein. Auf dem iPhone darf eine App das Netzwerk nicht danach absuchen.
- Koppel den Adapter nicht in den iOS-Einstellungen. Bluetooth-LE-Adapter werden in der App gefunden. Der OBDLink CX und der
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) fragen beim Verbinden nach dem Koppeln.
- Die Ausnahme ist der **OBDLink MX+**: Kopple ihn zuerst in den iPhone-Einstellungen unter Bluetooth und suche dann in Caruspex. Die Version aus TestFlight kann ihn nutzen, mit einem echten MX+ hat es aber noch niemand ausprobiert. Forks und selbst gebaute Versionen können ihn nicht nutzen, dafür müsstest du selbst bei OBDLink fragen.
- Die Dateien liegen in der App Dateien unter „Auf meinem iPhone“, „Caruspex“.

## Bei einem Test helfen

Es gibt ein Testblatt für fünf Minuten für [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) und für
das [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
