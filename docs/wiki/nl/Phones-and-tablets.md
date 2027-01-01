<!-- en: bf9a6848 -->
# Telefoons en tablets

De telefoonapp is hetzelfde programma als op de computer, met een indeling voor kleine schermen. De Android-app heeft een paar echte auto's uitgelezen
via Bluetooth, zie [Geteste auto's](Tested-cars.md). De iPhone-app heeft tot nu toe met **één echte auto** verbinding gemaakt, via Bluetooth LE. Dus
elke melding helpt.

## Android

Heeft Android 7 of nieuwer op een 64-bits ARM-apparaat nodig. Installeer haar zoals beschreven bij
[Installatie](Installation.md#android).

| Werkt | Werkt niet |
|---|---|
| Wifi, klassieke Bluetooth, Bluetooth LE | CAN-interfaces op de USB-poort |
| USB-adapters aan een OTG-kabel (FTDI, CH340, CP210x, PL2303) | netwerkkabels (ENET, DoIP) |
| KKL-kabels aan een OTG-adapter, alleen om uit te lezen (nieuw in 0.36, nog niet op een auto geprobeerd) | K+DCAN-kabels voor BMW |
| CAN-interfaces (SLCAN, GVRET) en ENET-adapters met eigen wifi | meten op de achtergrond, met twee uitzonderingen, zie hieronder |
| demo-auto en opnames | |

- **Toestemming**: Android 12 en nieuwer vragen om toegang tot *apparaten in de buurt*. Zonder die toestemming is geen enkele
  Bluetooth-adapter bereikbaar. Heb je geweigerd, sta het dan toe in de Android-instellingen van de app.
- **Locatie**: tot en met Android 11 toont het systeem nieuwe Bluetooth-apparaten alleen als de app de locatie mag gebruiken
  en de locatie aan staat. Caruspex leest niet uit waar je bent. Al gekoppelde adapters werken ook zonder.
- **Wifi-adapters** hebben geen internet. Vraagt Android of je verbonden wilt blijven, zeg dan ja.
- **Op de achtergrond**: een gestarte [boordcomputer](Live-values.md#more-measuring-pages) en de
  [kalibratie](Garage-and-backup.md#calibration) gaan door als je naar een andere app wisselt of het scherm uitzet. Een stille
  melding laat dat zien. Alle andere pagina's stoppen. **Op de achtergrond blijven werken** in de instellingen zet dit uit.
- **Bestanden**: opnames en logboeken staan in de eigen documentenmap van de app. Rapporten zijn HTML-pagina's.
- **Updates**: de app laat zien dat er een nieuwe versie is en de browser downloadt de APK; open die om te installeren.

CAN-interfaces en ENET via wifi zijn tot nu toe alleen met gesimuleerde apparaten geprobeerd, op Android en op de iPhone.

## iPhone en iPad

De app is in test via [TestFlight](https://testflight.apple.com/join/R3R5avF2) en staat **nog niet in de App Store**.

| Werkt | Werkt niet |
|---|---|
| Bluetooth LE-adapters, bijvoorbeeld Vgate iCar Pro BLE, vLinker met LE, OBDLink CX, Veepeak BLE, Kingbolen Ediag Elite (deze is bevestigd in een auto) | klassieke Bluetooth: goedkope stekkers met een pincode, **OBDLink LX** |
| Wifi-adapters | USB-, KKL- en netwerkkabels, CAN-interfaces aan een kabel |
| CAN-interfaces (SLCAN, GVRET) en ENET-adapters met eigen wifi | |
| demo-auto en opnames | |
| OBDLink MX+, nog niet met een echte geprobeerd, zie hieronder | |

- iOS vraagt één keer om **Bluetooth** en één keer om het **lokale netwerk**. Beide zijn nodig, afhankelijk van de adapter.
- **ENET via wifi**: typ het adres van de auto in. Een app mag op een iPhone het netwerk er niet naar doorzoeken.
- Koppel de adapter niet in de iOS-instellingen. Bluetooth LE-adapters worden in de app zelf gezocht. De OBDLink CX en de
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) vragen om koppelen wanneer je verbinding maakt.
- De uitzondering is de **OBDLink MX+**: koppel hem eerst in de iPhone-instellingen onder Bluetooth en zoek daarna in Caruspex. De versie uit TestFlight kan hem gebruiken, maar niemand heeft het nog met een echte MX+ geprobeerd. Forks en zelfgebouwde versies kunnen hem niet gebruiken, daarvoor zou je zelf bij OBDLink moeten vragen.
- Bestanden staan in de app Bestanden onder "Op mijn iPhone", "Caruspex".

## Helpen testen

Er is een testblad van vijf minuten voor [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) en voor
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
