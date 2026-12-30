# Caruspex op iPhone en iPad

De app is gratis en wordt getest via TestFlight van Apple. Hij staat nog niet in de App Store.

[Meedoen via TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Zo krijg je hem

1. Installeer [TestFlight](https://apps.apple.com/app/testflight/id899247664), de gratis app van Apple. Caruspex heeft iOS 15 of nieuwer nodig.
2. Open [de uitnodiging](https://testflight.apple.com/join/R3R5avF2) op hetzelfde apparaat en installeer Caruspex van daaruit.
3. Start Caruspex. De ingebouwde demo-auto werkt zonder adapter.

Nieuwe versies komen via TestFlight. Elke testversie werkt 90 dagen.

## Welke adapters werken

| Werkt | Werkt niet |
|---|---|
| Bluetooth LE, bijvoorbeeld Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Klassieke bluetooth: goedkope stekkers met pincode, OBDLink LX |
| Wifi-adapters | USB-, KKL- en netwerkkabels |
| OBDLink MX+, nog niet met een echte geprobeerd, zie hieronder | |

iOS vraagt één keer om bluetooth en één keer om het lokale netwerk. Afhankelijk van de adapter heeft Caruspex een van de twee nodig.

Koppel de adapter niet in de instellingen van iOS, Caruspex vindt hem zelf. Alleen de OBDLink CX en de WiCAN vragen om koppelen.

De uitzondering is de **OBDLink MX+**: koppel hem eerst in de iPhone-instellingen onder Bluetooth en zoek daarna in Caruspex. De versie uit TestFlight kan hem gebruiken, maar niemand heeft het nog met een echte MX+ geprobeerd. Forks en zelfgebouwde versies kunnen hem niet gebruiken, daarvoor zou je zelf bij OBDLink moeten vragen.

Tot nu toe heeft de app met een iPhone verbinding gemaakt met één echte auto, via Bluetooth LE. Een [testverslag](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) helpt iedereen, ook als iets niet werkt.
