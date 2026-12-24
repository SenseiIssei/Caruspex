<!-- en: 0dab13ce -->
# Telefoons en tablets

De telefoonapp is hetzelfde programma als op de computer, met een indeling voor kleine schermen. **Noch de Android- noch de
iPhone-app is al bevestigd met een echte adapter in een echte auto**, dus elke melding helpt.

## Android

Heeft Android 7 of nieuwer op een 64-bits ARM-apparaat nodig. Installeer haar zoals beschreven bij
[Installatie](Installation.md#android).

| Werkt | Werkt niet |
|---|---|
| Wifi, klassieke Bluetooth, Bluetooth LE | KKL-kabels en CAN-interfaces |
| USB-adapters aan een OTG-kabel (FTDI, CH340, CP210x, PL2303) | netwerkkabels (ENET, DoIP) |
| demo-auto en opnames | meten op de achtergrond |

- **Toestemming**: Android 12 en nieuwer vragen om toegang tot *apparaten in de buurt*. Zonder die toestemming is geen enkele
  Bluetooth-adapter bereikbaar. Heb je geweigerd, sta het dan toe in de Android-instellingen van de app.
- **Locatie**: tot en met Android 11 toont het systeem nieuwe Bluetooth-apparaten alleen als de app de locatie mag gebruiken
  en de locatie aan staat. Caruspex leest niet uit waar je bent. Al gekoppelde adapters werken ook zonder.
- **Wifi-adapters** hebben geen internet. Vraagt Android of je verbonden wilt blijven, zeg dan ja.
- **Bestanden**: opnames en logboeken staan in de eigen documentenmap van de app. Rapporten zijn HTML-pagina's.
- **Updates**: de app laat zien dat er een nieuwe versie is en opent de releasepagina.

## iPhone en iPad

De app is in test via TestFlight en staat **nog niet in de App Store**.

| Werkt | Werkt niet |
|---|---|
| Bluetooth LE-adapters, bijvoorbeeld Vgate iCar Pro BLE, vLinker met LE, OBDLink CX, Veepeak BLE | klassieke Bluetooth: goedkope stekkers met een pincode, **OBDLink MX+ en LX** |
| Wifi-adapters | USB-, KKL- en netwerkkabels, CAN-interfaces |
| demo-auto en opnames | |

- iOS vraagt één keer om **Bluetooth** en één keer om het **lokale netwerk**. Beide zijn nodig, afhankelijk van de adapter.
- Koppel de adapter niet in de iOS-instellingen. Bluetooth LE-adapters worden in de app zelf gezocht. Alleen de OBDLink CX
  vraagt om koppelen.
- Bestanden staan in de app Bestanden onder "Op mijn iPhone", "Caruspex".

## Helpen testen

Er is een testblad van vijf minuten voor [Android](../android.md#test-sheet-phone-and-adapter-in-five-minutes) en voor
[iPhone](../ios.md#test-sheet-iphone-and-adapter-in-five-minutes).
