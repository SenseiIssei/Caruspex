# Caruspex auf iPhone und iPad

Die App ist kostenlos und über Apples TestFlight im Test. Im App Store ist sie noch nicht.

[Bei TestFlight mitmachen](https://testflight.apple.com/join/R3R5avF2)

## So bekommst du sie

1. Installiere Apples kostenlose App [TestFlight](https://apps.apple.com/app/testflight/id899247664). Caruspex braucht iOS 15 oder neuer.
2. Öffne [die Einladung](https://testflight.apple.com/join/R3R5avF2) auf demselben Gerät und installiere Caruspex von dort.
3. Starte Caruspex. Das eingebaute Demo-Auto geht ohne Adapter.

Neue Versionen kommen über TestFlight. Jede Testversion läuft 90 Tage.

## Welche Adapter gehen

| Geht | Geht nicht |
|---|---|
| Bluetooth LE, zum Beispiel Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Klassisches Bluetooth: billige Stecker mit PIN, OBDLink LX |
| WLAN-Adapter | USB-, KKL- und Netzwerkkabel |
| OBDLink MX+, noch nicht mit einem echten ausprobiert, siehe unten | |

iOS fragt einmal nach Bluetooth und einmal nach dem lokalen Netzwerk. Je nach Adapter braucht Caruspex eines davon.

Kopple den Adapter nicht in den iOS-Einstellungen, Caruspex findet ihn selbst. Nur der OBDLink CX und der WiCAN fragen nach einer Kopplung.

Die Ausnahme ist der **OBDLink MX+**: Kopple ihn zuerst in den iPhone-Einstellungen unter Bluetooth und suche dann in Caruspex. Die Version aus TestFlight kann ihn nutzen, mit einem echten MX+ hat es aber noch niemand ausprobiert. Forks und selbst gebaute Versionen können ihn nicht nutzen, dafür müsstest du selbst bei OBDLink fragen.

Mit einem iPhone hat sich die App bisher mit einem echten Auto verbunden, über Bluetooth LE. Ein [Testbericht](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) hilft allen, auch wenn etwas nicht klappt.
