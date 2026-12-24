<!-- en: 0dab13ce -->
# Handys und Tablets

Die Handy-App ist dasselbe Programm wie am Computer, mit einem Aufbau für kleine Bildschirme. **Weder die Android- noch die
iPhone-App ist bisher mit einem echten Adapter in einem echten Auto bestätigt**, deshalb hilft jeder Bericht.

## Android

Braucht Android 7 oder neuer auf einem 64-Bit-ARM-Gerät. Installiere die App wie unter
[Installation](Installation.md#android) beschrieben.

| Geht | Geht nicht |
|---|---|
| WLAN, klassisches Bluetooth, Bluetooth LE | KKL-Kabel und CAN-Interfaces |
| USB-Adapter an einem OTG-Kabel (FTDI, CH340, CP210x, PL2303) | Netzwerkkabel (ENET, DoIP) |
| Demo-Auto und Mitschnitte | Messen im Hintergrund |

- **Berechtigung**: Android 12 und neuer fragen nach Zugriff auf *Geräte in der Nähe*. Ohne ihn ist kein Bluetooth-Adapter
  erreichbar. Wenn du abgelehnt hast, erlaube ihn in den Android-Einstellungen der App.
- **Standort**: Bis Android 11 zeigt das System neue Bluetooth-Geräte nur an, wenn die App den Standort nutzen darf und der
  Standort eingeschaltet ist. Caruspex liest nicht aus, wo du bist. Bereits gekoppelte Adapter gehen auch ohne.
- **WLAN-Adapter** haben kein Internet. Wenn Android fragt, ob du verbunden bleiben willst, sag Ja.
- **Dateien**: Mitschnitte und Protokolle liegen im eigenen Dokumentenordner der App. Berichte sind HTML-Seiten.
- **Updates**: Die App zeigt an, dass es eine neue Version gibt, und öffnet die Release-Seite.

## iPhone und iPad

Die App ist über TestFlight im Test und **noch nicht im App Store**.

| Geht | Geht nicht |
|---|---|
| Bluetooth-LE-Adapter, zum Beispiel Vgate iCar Pro BLE, vLinker mit LE, OBDLink CX, Veepeak BLE | klassisches Bluetooth: billige Stecker mit PIN, **OBDLink MX+ und LX** |
| WLAN-Adapter | USB-, KKL- und Netzwerkkabel, CAN-Interfaces |
| Demo-Auto und Mitschnitte | |

- iOS fragt einmal nach **Bluetooth** und einmal nach dem **lokalen Netzwerk**. Je nach Adapter wird beides gebraucht.
- Koppel den Adapter nicht in den iOS-Einstellungen. Bluetooth-LE-Adapter werden in der App gefunden. Nur der OBDLink CX
  fragt nach dem Koppeln.
- Die Dateien liegen in der App Dateien unter „Auf meinem iPhone“, „Caruspex“.

## Bei einem Test helfen

Es gibt ein Testblatt für fünf Minuten für [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) und für
das [iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
