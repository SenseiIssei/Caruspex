# Caruspex

<!-- languages -->
[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Italiano](README.it.md) · **Nederlands** · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Türkçe](README.tr.md) · [العربية](README.ar.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md)
<!-- /languages -->

[![Build](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml/badge.svg)](https://github.com/SenseiIssei/Caruspex/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Android-lightgrey)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

Open-source voertuigdiagnose voor Windows, Linux, macOS en Android, geschreven in Rust met een Tauri 2-interface.
Eén kabel of dongle, één applicatie: foutcodes lezen en wissen, live sensorgegevens bekijken,
de gereedheid voor de uitlaatgassenkeuring controleren en met VW/Audi-regeleenheden praten op byteniveau via een K-Line-kabel.

![Overzicht met live meters](docs/screenshot-overview.png)

<!-- start -->
## In drie stappen beginnen

**1. Een adapter voor de diagnosestekker**

| Je auto | Wat past |
|---|---|
| Bijna elke auto: benzine vanaf 2001, diesel vanaf 2004, in de VS vanaf 1996 | Een [ELM327-adapter](https://senseiissei.github.io/Caruspex/nl/elm327-bluetooth.html) via USB, Bluetooth of wifi, of een [OBDLink](https://senseiissei.github.io/Caruspex/nl/obdlink-stn.html) |
| VW, Audi, Seat en Skoda van ongeveer 1990 tot 2004 | Een [KKL-kabel](https://senseiissei.github.io/Caruspex/nl/kkl.html) (VAG 409.1), het liefst met FTDI-chip: die bereikt alle regeleenheden |
| BMW en Mini vanaf de F-serie | Een ELM327-adapter of een [ENET-kabel](https://senseiissei.github.io/Caruspex/nl/enet.html) |

Nog geen adapter? De ingebouwde demo-auto laat alles ook zonder zien. Alle andere kabels staan onder [adapters en interfaces](https://senseiissei.github.io/Caruspex/nl/interfaces.html).

**2. Downloaden, gratis en zonder account**

[Windows](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) · [macOS (Apple Silicon)](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) · [Linux AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) · [Debian, Ubuntu](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) · [Android](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) · [iPhone, iPad (TestFlight)](https://testflight.apple.com/join/R3R5avF2) · [alle bestanden](https://github.com/SenseiIssei/Caruspex/releases/latest)

De pakketten zijn nog niet ondertekend, daarom vraagt het systeem één keer om bevestiging. Windows: "Meer informatie", dan "Toch uitvoeren". macOS: na de eerste poging Systeeminstellingen, Privacy en beveiliging, "Open toch". Android: open het bestand en sta de browser één keer toe onbekende apps te installeren. Android vraagt dat omdat de app niet uit de Play Store komt.

**3. Insteken, contact aan, "Adapters zoeken"**

Caruspex laat zien wat het vond, één klik verbindt. Het leest; fouten wissen of een onderdeel bewegen doet het pas nadat het je dat heeft gevraagd. De iPhone-app wordt getest via [TestFlight](https://testflight.apple.com/join/R3R5avF2) en staat nog niet in de App Store. Tot nu toe is het op maar weinig echte auto's geprobeerd, dus een [testverslag](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) helpt iedereen.
<!-- /start -->

<!-- docs -->
**Documentatie:** [installeren, eerste stappen, elke adapter en interface, privacy, veelgestelde vragen](https://senseiissei.github.io/Caruspex/nl/index.html), in alle 18 talen.

**Wiki:** [elke pagina van de app, alle adapters, de opdrachtregel en hoe Caruspex is gebouwd](https://github.com/SenseiIssei/Caruspex/wiki/Home-nl).

**Zonder installatie:** [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html?lang=nl) leest en wist foutcodes in Chrome of Edge (prototype), en de [foutcodedatabase](https://senseiissei.github.io/Caruspex/nl/dtc/index.html) legt meer dan 3.400 algemene codes uit, elk op een eigen pagina.
<!-- /docs -->

<!-- contrib -->
**Bijdragen:** code, vertalingen en testrapporten zijn welkom, zie [CONTRIBUTING.md](CONTRIBUTING.md) (in het Engels). Vragen, ideeën en ervaringen met je auto horen thuis in de [Discussions](https://github.com/SenseiIssei/Caruspex/discussions).
<!-- /contrib -->

<!-- ask -->
**Een vraag of een probleem?** Stuur een mail naar [dev@senseiissei.dev](mailto:dev@senseiissei.dev) of schrijf op [GitHub](https://github.com/SenseiIssei/Caruspex/issues/new/choose), allebei is goed. Op GitHub kan iedereen meelezen. Laat het chassisnummer en andere privégegevens weg als je die niet wilt delen.
<!-- /ask -->

De naam komt van de *haruspex*, de Romeinse waarzegger die voortekenen las in ingewanden. Caruspex leest die van de auto.

De applicatie spreekt 20 talen, zowel de interface als elke foutcodetekst: Engels, Duits, Spaans,
Frans, Portugees, Italiaans, Nederlands, Pools, Tsjechisch, Russisch, Oekraïens, Turks, Arabisch (van rechts naar links), Hebreeuws, Chinees (vereenvoudigd en traditioneel),
Japans, Koreaans, Hindi en Indonesisch. De taal volgt de systeemtaal, kan in de instellingen worden gewijzigd of
per sessie worden afgedwongen met `--language fr` enzovoort. Hoe vertalingen worden gemaakt en gecontroleerd, staat in
[translations/TRANSLATING.md](translations/TRANSLATING.md).

## Functies

### Kent de auto
- Na het verbinden leest Caruspex het VIN en vertelt het welke auto het is: merk, model, generatie, bouwjaar.
- Een catalogus van meer dan 8.800 modelgeneraties van 583 merken, van 1980 tot nu, inclusief merken die niet meer bestaan.
- Per generatie: welke diagnoseaansluiting, waar die zit, welk protocol, en of OBD-II, een KKL-kabel of alleen het eigen gereedschap van de fabrikant werkt.
- Een VIN-controle voor elk VIN: fabrikant, land, bouwjaar, controlecijfer, modelcode.
- Een garage die elke auto herkent aan zijn VIN en de geschiedenis van de controles en kilometerstanden bijhoudt.

![Voertuigen](docs/screenshot-vehicles.png)

### Gezondheidscheck met één knop
- Leest het foutgeheugen, de gereedheidsmonitoren en de componenttests en bewaakt daarna een halve minuut lang mengsel, temperaturen, zuurstofsensoren en laadspanning.
- Een score van 0 tot 100 waarbij elk verloren punt in gewone woorden wordt uitgelegd, met de volgende stap.
- Klaar voor de uitlaatgassenkeuring? Welke monitor nog openstaat en hoe je rijdt om hem af te ronden.
- Een keuringsrapport als PDF, om af te drukken of mee te nemen naar de garage.

![Gezondheidscheck](docs/screenshot-health.png)

### Foutgeheugen
- Opgeslagen, in afwachting zijnde en permanente codes; bij meerdere regeleenheden toont elke code wie hem heeft gemeld (motor, versnellingsbak).
- Ongeveer 9.400 standaardcodes (P, C, B, U) plus fabrikantcodes voor VAG, Ford, GM, Toyota, Honda, Nissan, Hyundai/Kia, Subaru en meer. Een P1-code wordt gelezen zoals het herkende merk hem bedoelt.
- Een stoplicht per code en de vraag die iedereen als eerste stelt: mag ik doorrijden?
- Gebruikelijke oorzaken, dingen die je zelf kunt controleren en een grove kostenklasse.
- De auto in doorzichtige weergave laat zien waar het betreffende onderdeel zit.
- Wissen met een duidelijke waarschuwing en automatisch opnieuw uitlezen; CSV-export.
- Na een reparatie vraagt het wat het uiteindelijk was. Het antwoord blijft bij de auto, en je kunt het delen.

![Foutgeheugen](docs/screenshot-faults.png)

### Wat moet ik nu doen?
- Eén pagina die alles wat Caruspex vond in drie stappen sorteert: nu stoppen, binnenkort naar de garage, kan wachten.
- Elk punt met één duidelijke zin waarom, een grove kostenindicatie en een briefje om in de garage te laten zien (code, regeleenheid, gebied, gebruikelijke oorzaken).
- OBD kan niet zien of de motorstoringslamp knippert of dat er een rode waarschuwingslamp brandt: twee vinkjes vragen ernaar, en een knipperende lamp met misfires zet het punt op "nu stoppen".

![Wat moet ik nu doen](docs/screenshot-todo.png)

### Tweedehandsauto controleren
- Voor de bezichtiging voor je koopt: komt het VIN in de auto overeen met de papieren en de catalogus, klopt de kilometerstand tussen de regeleenheden, zijn de fouten kort daarvoor gewist (afstand en tijd sinds het wissen)?
- Gereedheidsmonitoren, opgeslagen fouten, de gezondheidscheck en bij elektrische auto's de toestand van de accu.
- Een stoplicht, de vragen voor de verkoper en een pdf voor de aankoop.

![Tweedehandsauto controleren](docs/screenshot-used-car.png)

### Röntgenweergave in 3D
- De verbonden auto als glazen model dat je kunt draaien: motor of motoren, versnellingsbak, tank of hoogspanningsaccu, uitlaat, radiateur, de 12 V-accu en de OBD-aansluiting, ingedeeld naar de carrosserie en aandrijving van de herkende auto.
- Elke regeleenheid die de scan vond zit waar hij meestal zit, verbonden met zijn datalijnen (aandrijflijn- en comfort-CAN); terwijl Caruspex leest, reizen kleine pakketjes naar de regeleenheid waaraan wordt gevraagd.
- Fouten laten hun gebied oplichten en kleuren de verantwoordelijke regeleenheid rood, live-waarden staan op het onderdeel waar ze bij horen en "Auto controleren" laat de camera naar elke bevinding vliegen. Lagen kunnen een voor een worden uitgezet.
- Typische afmetingen voor de carrosserie en het tijdperk, geen replica van het exacte model: de ontwerpgegevens en bedradingsschema's van de fabrikanten zijn niet vrij beschikbaar.

![Röntgenweergave](docs/screenshot-xray.png)

![Auto's en motoren uit de catalogus in de röntgenweergave](docs/xray-cars.png)

### Live-waarden
- Elke mode 01-waarde van SAE J1979 tot en met PID C4: 145 PID's met meer dan 300 uitlezingen, gegroepeerd en doorzoekbaar.
- Kilometerstand, versnelling, olietemperatuur, brandstofverbruik, koppel, turbodruk, uitlaattemperaturen, roetfilter, AdBlue, NOx en hybride accu, voor zover de auto ze doorgeeft.
- Doorlopende grafiek en CSV-opname.

![Live-waarden](docs/screenshot-live.png)

### Meten
- Boordcomputer: verbruik live en gemiddeld, kosten, CO2, afstand en een score voor een rustige rijstijl, ook voor auto's zonder eigen boordcomputer.
- Prestaties: 0 tot 100 km/h, 80 tot 120, kwartmijl en remweg uit het snelheidssignaal (alleen op afgesloten wegen).
- Accu en dynamo: rustspanning, spanningsdip bij het starten, laadspanning met en zonder belasting, begeleid in vier stappen.

### Controle
- Gereedheidsmonitoren in gewone woorden, freeze frame, VIN.
- Componentbewaking in mode 06 met waarde en grenzen, misfire-tellers per cilinder.
- ECU-namen, kalibratie-ID's en checksums uit mode 09, per regeleenheid.
- Ruwe ELM327-terminal.

### Adaptertest
- Echte ELM327 of namaak? Het vraagt de commando's van elke versie op, meet de reactietijd en zegt eerlijk wat daaruit volgt.
- Herkent OBDLink en andere STN-adapters.
- Schrijft nooit iets naar de adapter.

![Adaptertest](docs/screenshot-adapter.png)

### Elke kabel, elke weg naar de auto
Caruspex ontdekt zelf wat is aangesloten en welke taal de auto spreekt.

| Interface | Voorbeelden | Hoe |
|---|---|---|
| ELM327 via USB, Bluetooth, Bluetooth LE, Wi-Fi | goedkope ELM327, Vgate, vLinker, Veepeak | seriële poort, gekoppeld of direct BLE, TCP |
| STN-chips | OBDLink SX, EX, MX+, CX | als ELM327, met snellere timing |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik, Godiag, VAS 5054A in J2534-modus | het 64-bit-stuurprogramma van de fabrikant, CAN met ISO-TP door Caruspex |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | seriële poort, gevonden door de automatische poortzoektocht |
| candleLight (Windows, macOS) | CANable, CANtact | rechtstreeks via USB, zonder driver te installeren |
| GVRET | Macchina M2 en A0, ESP32RET | seriële poort of wifi, dat laatste ook op een telefoon |
| SocketCAN (Linux) | PEAK PCAN-USB, Kvaser, CANable met candleLight, Raspberry Pi CAN-hats | can0 en verwanten |
| KKL-kabel (VAG 409.1) | FTDI- of CP2102-kabels | K-Line, KWP1281 en KWP2000 |
| ENET-kabel | BMW en Mini vanaf de F-serie | HSFZ via Ethernet |
| DoIP-kabel | veel auto's vanaf ongeveer 2016 | ISO 13400 via Ethernet |

Op elk daarvan werken dezelfde functies: OBD-II en OBD op UDS, elke regeleenheid via UDS, BMW-
adressering, luisteren naar broadcastwaarden (Tesla), opnemen en afspelen.

candleLight, GVRET en CAN via wifi zijn tot nu toe alleen geprobeerd met gesimuleerde apparaten, niet met echte.

![Verbinden](docs/screenshot-connect.png)

### Alle regeleenheden via CAN (UDS)
- Met een gewone ELM327 vraagt Caruspex alle regeleenheden één voor één: motor, versnellingsbak, ABS, airbag, instrumentenpaneel, klimaat en meer, bij de meeste auto's vanaf ongeveer 2008.
- Foutgeheugen per eenheid met het soort storing (kortsluiting, onderbreking, onwaarschijnlijk ...), onderdeelnummer, software- en hardwareversie.
- Adreslijsten voor VAG, BMW en Mini, Ford, Mazda, GM, Toyota, Nissan, Hyundai/Kia, Renault en PSA; voor al het andere een zoektocht over de gebruikelijke adressen.
- BMW en Mini vanaf de F-serie met de eigen uitgebreide adressering van BMW via 6F1, plus een zoektocht over alle 160 diagnoseadressen; foutcodes in het BMW-formaat zoals ISTA ze toont (bijv. 480A10).
- Wissen per eenheid, met een waarschuwing.

![Alle regeleenheden](docs/screenshot-ecus.png)

### VW en Audi via een KKL-kabel (KWP1281 en KWP2000)
- Gasklephuis aanleren: de echte basisinstelling in meetblok 060 of 098 (alleen via KWP1281; via KWP2000 en TP 2.0 voorlopig geblokkeerd, omdat er geen veilige manier gedocumenteerd is).
- Alle regeleenheden scannen, inclusief ABS, airbag, instrumentenpaneel en comfort, met een afdrukbaar rapport.
- Adaptatiekanalen en uitgangstests, bewust alleen-lezen.

### Fabrikantwaarden en eigen waarden
- Accu's van elektrische auto's: conditie, lading, celspanningen met spreiding, temperaturen, voor Hyundai Kona en Ioniq, Kia e-Niro, Renault Zoe, Nissan Leaf en Tesla Model 3 en Y (door te luisteren op de CAN-bus); elke waarde met een gedocumenteerde bron.
- Fabrikantwaarden voor ongeveer 640 extra voertuigen uit het [OBDb](https://github.com/OBDb)-project (accu, bandenspanning, olie, kilometerteller en meer), automatisch aangeboden voor de herkende auto; elke formule wordt gecontroleerd met de eigen decoder van OBDb.
- Laad je eigen waarden in het veelgebruikte Torque-CSV-formaat, met een complete evaluator voor Torque-formules.

![Accu en laden](docs/screenshot-battery.png)

### Opnemen en afspelen
- Neem een sessie met de auto op in een bestand en speel hem later zonder auto af, handig bij het zoeken naar fouten.

### Zonder auto of adapter
- Een ingebouwde demo-auto: hij rijdt, warmt op, heeft een paar fouten opgeslagen en praat als een echte ELM327 via CAN.
- Een offline lexicon van alle codes, te filteren op merk.

### Uiterlijk en gevoel
- Een nieuwe interface in de stijl van Odysync: rustig, donker, met soepele overgangen.
- Stap voor stap verbinden met een automatische zoektocht over alle poorten en, als het mislukt, een korte checklist voor dat soort verbinding (stuurprogramma, koppelen, contact, bitsnelheid, kloonadapters) met wat Caruspex al heeft uitgezocht.
- Beginner- en expertmodus: beginners zien de pagina's voor elke dag, de werkplaatstools (KKL, aanpassing, ruwe commando's, adressen) verschijnen in de expertmodus.
- 20 talen; instellingen gelden direct.
- Laat het weten als er een nieuwe versie is: bij het starten vraagt het GitHub om de nieuwste release en verder niets (geen gegevens
  over jou of de auto); kan in de instellingen worden uitgezet.

## Ondersteunde voertuigen

Elk voertuig met OBD-II of EOBD: in Europa benzineauto's vanaf 2001 en diesels vanaf 2004, in de VS vanaf 1996. Oudere VW, Audi, Seat en Skoda vanaf ongeveer 1990 werken via de KKL-kabel. De pagina Voertuigen vertelt welke weg voor een bepaalde auto werkt.

| Tijdperk | Bus | Voorbeelden |
|---|---|---|
| tot ongeveer 1995 | fabrikantspecifiek | VAG met KKL via de 2x2-stekkers, verder alleen werkplaatsgereedschap |
| 1996 tot ongeveer 2003 | K-Line (ISO 9141-2, KWP2000) | Audi A2, VW Golf IV, Toyota, Renault |
| vanaf ongeveer 2004 | CAN (ISO 15765-4) | Audi A4 B7, VW Golf V, moderne Japanse auto's |
| VS tot ongeveer 2005 | SAE J1850 PWM en VPW | Ford, Chevrolet |
| nieuwste auto's | OBD op UDS (SAE J1979-2) | in de VS verplicht vanaf modeljaar 2027, nu al in enkele nieuwere auto's; automatisch herkend en vertaald |
| BMW en Mini vanaf de F-serie | ENET (HSFZ via Ethernet) of D-CAN met 6F1-adressering | elke regeleenheid |
| veel auto's vanaf ongeveer 2016 | DoIP (ISO 13400) met een DoIP-kabel | OBD via Ethernet, automatisch gevonden |
| Tesla Model 3 en Y | geen OBD: broadcast-CAN-frames | accu, cellen, temperaturen, snelheid, kilometerstand door te luisteren (adapterkabel achter op de middenconsole, niet op de diagnoseaansluiting) |

Zuiver elektrische auto's hoeven geen OBD-II-emissiegegevens te leveren. Sommige antwoorden toch gedeeltelijk; voor auto's zonder enig antwoord maar met verkeer op de bus maakt Caruspex verbinding om te luisteren en leest het wat de ingebouwde pakketten kennen (tot nu toe Tesla Model 3 en Y).

## Ondersteunde adapters

- Elke **ELM327**-compatibele adapter: USB, klassieke Bluetooth (direct via RFCOMM op Windows en Linux zodra gekoppeld, of via zijn COM-poort), **Bluetooth LE**
  (Vgate iCar Pro BLE, vLinker, OBDLink CX, Veepeak BLE en andere adapters met de gebruikelijke GATT-diensten; gevonden door een
  scan, zonder koppelen) of Wi-Fi via TCP
- Een **ENET-kabel** (OBD naar RJ45) voor BMW en Mini vanaf de F-serie: Caruspex vindt de auto op het netwerk
  (HSFZ, poorten 6811 en 6801) en leest elke regeleenheid via Ethernet, zonder adapterchip ertussen. De computer
  heeft een automatisch adres (169.254.x.x) nodig, dat Windows, macOS en Linux zelf toewijzen als geen DHCP antwoordt.
  Ook hier leest Caruspex alleen; coderen en flashen blijven bij E-Sys, ISTA of de tuningtools.
- Elke **KKL-kabel (VAG 409.1)**. Kabels op basis van FTDI of CP2102 zijn veel betrouwbaarder op de K-Line dan de
  goedkoopste namaak; voor KWP1281 wordt een echte FTDI FT232RL aanbevolen.
  Ook op een Android-telefoon met een OTG-adapter, alleen om uit te lezen (nieuw in 0.36, nog niet op een auto geprobeerd).
- De open-source **OpenDIAG-adapter** (ESP32-S3): ELM327 via USB en Bluetooth LE, en zijn J2534-driver. Firmware in [opendiag-firmware](https://github.com/maximus64/opendiag-firmware), print in [opendiag-hardware](https://github.com/maximus64/opendiag-hardware). Getest met auto's via USB en Bluetooth LE, nog niet via J2534.

Eigen interfaces zoals Delphi DS150E, Autocom of VAS 5054A worden niet ondersteund, ze spreken geen ELM327.

| Functie | ELM327 | KKL 409.1 |
|---|---|---|
| Motorfouten lezen en wissen | ja | ja |
| Live-waarden, freeze frame, gereedheid | ja | ja |
| ABS, airbag, instrumentenpaneel, comfort | via CAN, vanaf ongeveer 2008 | ja |
| Meetblokken van de fabrikant | **nee** | ja |
| **Gasklephuis aanleren** | **nee** | ja |

Dit is een hardwarebeperking, geen softwarebeperking: KWP1281 is een blokprotocol waarin elke byte door
de andere kant wordt bevestigd. De ELM327-firmware verwerkt alleen hele verzoek/antwoord-paren.
Een KKL-kabel voert de K-Line ruw door, zodat Caruspex het protocol zelf kan spreken.

### Twee VAG-protocollen, automatisch herkend

| Protocol | Typisch voor | Basisinstellingen |
|---|---|---|
| KWP1281 (blokprotocol) | 1.4 MPI-motoren | eigen commando (blok 0x28) |
| KWP2000 (ISO 14230) | 1.6 FSI met Bosch MED | voorlopig geblokkeerd, geen veilige manier gedocumenteerd |

Adaptatiekanalen en uitgangstests zijn momenteel geïmplementeerd op het KWP1281-pad; bij KWP2000 meldt de
applicatie dat in plaats van stilzwijgend te falen.

VW, Audi, Seat en Skoda van ongeveer 2004 tot 2012 gebruiken VW TP 2.0 via CAN. De app bereikt daar alle regeleenheden via een ruwe CAN-interface (J2534, SLCAN, SocketCAN, PCAN, Kvaser). Het opdrachtregelprogramma (`caruspex_cli tp20`) kan het ook met een ELM327- of STN-adapter, alleen lezen. Tot nu toe is dit getest met gesimuleerde regeleenheden, niet aan een auto.

## Highlights

- **Twee complete diagnosestacks**: standaard OBD-II/EOBD via elke ELM327-adapter, en VW/Audi
  fabrikantdiagnose (KWP1281 en KWP2000) via een ruwe KKL K-Line-kabel.
- **Protocollen van nul af zelf gebouwd**: KWP1281 bevestigt elke afzonderlijke byte met zijn complement,
  iets wat ELM327-firmware niet kan. Caruspex stuurt de K-Line zelf aan, inclusief het 5-baud-wekadres
  dat bit voor bit wordt verzonden door het seriële break-signaal te schakelen, met timing op basis van deadlines, zodat
  de jitter van de planner van het besturingssysteem zich niet over de tien bits ophoopt.
- **Automatische protocolherkenning**: na het wekken laten de twee sleutelbytes van de ECU zien of hij
  KWP1281 of KWP2000 (ISO 14230) spreekt; Caruspex schakelt daarop om.
- **Modulaire Rust-workspace**: één crate per gebied (adapterverbindingen, protocollen, netwerk en CAN, voertuigen, gegevens,
  opnamen, analyse, demo-auto, opdrachtregelprogramma), met daarbovenop de Tauri-applicatie. De kern weet niets
  van de interface, dus de app en het opdrachtregelprogramma draaien op precies dezelfde code.
- **Getest zonder auto**: gesimuleerde ECU's (`crates/caruspex-protocols/tests/common/`) bootsen de
  byte-voor-byte-handshake na, nepgateways vervangen ENET en DoIP, een nep-J2534-driver dekt het PassThru-pad
  en een Python-ELM327-simulator maakt end-to-end-runs van de app mogelijk.
- **Eén set vertalingen**: de kern en de interface delen dezelfde vertaalbestanden in
  `translations/<code>/`, in 20 talen. De kern zoekt zijn teksten op via de Engelse tekst, de interface bouwt
  zijn catalogi uit dezelfde bestanden.
- **Herkent elke auto**: een VIN-decoder met 1.280 fabrikantcodes en een catalogus van meer dan 8.800
  modelgeneraties sinds 1980 laten zien welke auto is aangesloten en wat ermee werkt.
- **Ingebouwde demo-auto**: een ELM327 in hetzelfde proces met een motor en een versnellingsbak op CAN, zodat alles
  zonder hardware kan worden uitgeprobeerd.
- **Gegenereerde gegevens, niet met de hand getypt**: ongeveer 16.000 foutcodes, veel ervan berekend uit regelmatige codefamilies
  (per cilinder, per bank, per zuurstofsensor) door `tools/gen_dtc.py`.

## Techniek

| Gebied | Technologie |
|---|---|
| Taal | Rust (edition 2024) |
| Interface | Tauri 2 met React 19 en TypeScript, gebouwd met Vite |
| Bibliotheken | `serialport` (seriële poorten), `btleplug` (Bluetooth LE), `libloading` (J2534-drivers) |
| Lokalisatie | Eén set JSON-bestanden in `translations/` voor kern en interface, 20 talen |
| Build | Cargo-workspace, npm voor de interface |
| Tests | `cargo test` tegen gesimuleerde ECU's, nepgateways en een nep-J2534-driver |
| Tooling | Python 3 (code- en tabelgeneratoren, vertaalcontroles, ELM327-simulator) |
| Platforms | Windows 10 en 11, Linux, macOS, Android |

<!-- tested -->
## Getest met

Wat tot nu toe echt met Caruspex is uitgeprobeerd, eerlijk opgesomd. Al het andere is volgens de normen gebouwd en getest tegen nagebootste regeleenheden, nep-gateways en nep-drivers, maar nog niet in een echte auto.

| Auto | Interface | Werkt | Nog open | Versie, rapport |
| --- | --- | --- | --- | --- |
| Acura TL II, 2000, V6 | ELM327 v1.5, Bluetooth | livewaarden, gereedheid en fouten via OBD (de auto meldt geen VIN) | gewijzigd in 0.34.1, nog niet bevestigd op de auto | 0.34.0, [#414](https://github.com/SenseiIssei/Caruspex/issues/414) |
| Audi A4 B7, 2007, 2.0 TDI | OBDLink EX, USB | • VIN, gereedheid en fouten via OBD<br>• fouten gelezen: motor, ABS, airbag, airco, instrumentenpaneel, startonderbreker, comfortsysteem | geprobeerd met een eigen build van de melder, nog niet met een uitgebrachte versie | 0.40.0, [#615](https://github.com/SenseiIssei/Caruspex/issues/615) |
| Audi A4 B8, 2010, 2.0 TDI (CAHB) | OBD-Diag AGV4000B v1.3 | VIN, gereedheid en fouten via OBD | afzonderlijke regeleenheden | 0.29.0, [#137](https://github.com/SenseiIssei/Caruspex/issues/137) |
| Audi A6 C5 Avant, 2001, 1.8T (AWT) | KKL-kabel, VAG 409.1, FTDI FT232R | • fouten gelezen: motor, ABS, airbag, instrumentenpaneel<br>• antwoordt: startonderbreker<br>• meetwaardeblokken | • niet gevonden: airco<br>• gewijzigd in 0.30.0, nog niet bevestigd op de auto | 0.29.0, [#69](https://github.com/SenseiIssei/Caruspex/issues/69) |
| Audi TT 8N, 1.8T (BAM) | KKL-kabel, FTDI FT232R | • fouten gelezen: motor, ABS, airbag, instrumentenpaneel<br>• antwoordt: startonderbreker<br>• meetwaardeblokken | • antwoordt maar soms: ABS<br>• niet gevonden: airco<br>• gewijzigd in 0.30.0, nog niet bevestigd op de auto | 0.29.0 ([a2aaf94d](https://github.com/SenseiIssei/Caruspex/commit/a2aaf94d)), [#72](https://github.com/SenseiIssei/Caruspex/issues/72), [#110](https://github.com/SenseiIssei/Caruspex/issues/110), [#133](https://github.com/SenseiIssei/Caruspex/issues/133), met logboek |
| BMW i4 G26 | ENET-netwerkkabel | • 28 regeleenheden met hun fouten<br>• hoogspanningsbatterij en kilometerstand | OBD-waarden via deze kabel | 0.28.0 ([84e3c5b5](https://github.com/SenseiIssei/Caruspex/commit/84e3c5b5)), [#117](https://github.com/SenseiIssei/Caruspex/issues/117), [#119](https://github.com/SenseiIssei/Caruspex/issues/119), met logboek |
| Fiat Doblo, 2013, 1.6 Multijet | Vgate iCar Pro 2S, Bluetooth | livewaarden, gereedheid en fouten via OBD (de auto meldt geen VIN) | afzonderlijke regeleenheden | 0.34.0, [#427](https://github.com/SenseiIssei/Caruspex/issues/427) |
| Ford E-350, 1999, V10 | ELM327 v1.5, Bluetooth | livewaarden, gereedheid en fouten via OBD (de auto meldt geen VIN) |  | 0.34.0, [#366](https://github.com/SenseiIssei/Caruspex/issues/366) |
| Ford F-150, 2017, 2.7 EcoBoost | OBDLink MX+, Bluetooth | • VIN, gereedheid en fouten via OBD<br>• 15 regeleenheden met hun fouten |  | 0.41.0, [#713](https://github.com/SenseiIssei/Caruspex/issues/713) |
| Opel Combo E, 2020 | OpenDIAG, USB and Bluetooth LE | • VIN, gereedheid en fouten via OBD<br>• fouten gelezen: motor, ABS | antwoordt maar soms: ABS | 0.41.0, [#690](https://github.com/SenseiIssei/Caruspex/issues/690), [#692](https://github.com/SenseiIssei/Caruspex/issues/692) |
| Opel Zafira B, 2012 | OpenDIAG, USB and Bluetooth LE | VIN, gereedheid en fouten via OBD | afzonderlijke regeleenheden | 0.41.0, [#687](https://github.com/SenseiIssei/Caruspex/issues/687), [#689](https://github.com/SenseiIssei/Caruspex/issues/689) |
| VW Golf IV, 2001, 1.6 (AZD) | KKL-kabel, VAG 409.1, CH340 | • fouten gelezen: motor, ABS, airbag, airco, instrumentenpaneel, comfortsysteem<br>• fouten gewist: motor, ABS, airbag, airco, comfortsysteem | • antwoordt maar soms: airbag, airco<br>• geprobeerd met een eigen build van de melder, nog niet met een uitgebrachte versie | 0.39.0, [#605](https://github.com/SenseiIssei/Caruspex/issues/605) |
| geen, adaptertest zonder auto | OBDLink met de STN2232-chip | chip, firmware en commando's herkend |  |  |
|  | alle andere adapters en interfaces |  | nog niet in een echte auto getest |  |

Caruspex in je eigen auto geprobeerd? Stuur dan een [testrapport](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml): elk rapport komt in deze lijst, per merk en interface.
<!-- /tested -->

<!-- help -->
## Hoe je kunt helpen

Caruspex is een hobbyproject waar ik in mijn vrije tijd aan werk. Sommige dingen kan ik niet in mijn eentje, en elk daarvan helpt alle gebruikers:

- **Probeer het in je auto.** Behalve met de demo-auto is bijna alles tot nu toe alleen getest tegen nagebootste regeleenheden. Een kort [testrapport](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) met auto, adapter en wat wel of niet werkte, is de nuttigste hulp van allemaal. Ik zoek vooral:
  - auto's met een K-Line, zoals de VW-groep tot ongeveer 2005 of BMW uit de E-serie, met een KKL- of OBDLink-kabel;
  - diesels uit de VW-groep: of de motorregeleenheid de uitgebreide diagnosesessie voor de roetwaarden toestaat, stationair en tijdens het rijden;
  - nieuwere auto's met DoIP (VW MEB, Volvo, Mercedes met MBUX): de lijst met regeleenheden die een scan vindt;
  - elektrische auto's, vooral Tesla Model S en X, BYD, Xpeng en NIO.
- **Deel een opname.** Neem in de app een sessie op en kies **Opname delen**: dat verwijdert persoonlijke gegevens en laat je zien wat er overblijft voordat er iets je computer verlaat. Opnames laten precies zien hoe een auto antwoordt, zodat ik hem kan ondersteunen zonder hem hier te hebben.
- **Wijs me op vrije bronnen.** Fabrikantspecifieke foutcodes (bijvoorbeeld van BMW, Opel, Renault, PSA en Volvo), de precieze plek van de OBD-aansluiting en signalen voor meer auto's komen er alleen in uit bronnen die vrij gebruikt mogen worden (CC0, CC BY, CC BY-SA, MIT of publiek domein). Ken je er een, open dan een issue met de link. Het helpt ook als je me vertelt waar de aansluiting in je eigen auto zit.
- **Verbeter een vertaling.** Caruspex spreekt 20 talen, en de meeste zijn nog door geen enkele moedertaalspreker nagelezen. Klinkt iets vreemd in jouw taal, dan laat [translations/TRANSLATING.md](translations/TRANSLATING.md) zien hoe je het verbetert.
- **Code.** Pull requests zijn welkom, zie [CONTRIBUTING.md](CONTRIBUTING.md).
- **Trakteer me op een koffie.** Caruspex is gratis en blijft gratis. Heeft het je een bezoek aan de garage bespaard, dan kun je het steunen op [GitHub Sponsors](https://github.com/sponsors/SenseiIssei), [PayPal](https://paypal.me/DevMercySF) of [Ko-fi](https://ko-fi.com/senseiissei).

[![Sponsors](https://senseiissei.github.io/Caruspex/sponsors.svg)](https://github.com/sponsors/SenseiIssei)
<!-- /help -->

## Downloaden

Kant-en-klare pakketten staan op de [releasepagina](https://github.com/SenseiIssei/Caruspex/releases):

| Systeem | Bestand | Opmerkingen |
|---|---|---|
| Windows 10 en 11, 64-bit | `Caruspex-<version>-windows-x64-setup.exe` | Installeert zonder beheerdersrechten en kan `caruspex_cli` aan het zoekpad toevoegen. Werkt een geïnstalleerde 0.8 ter plekke bij en installeert de WebView2-runtime alleen als die ontbreekt |
| Windows 10 en 11, 64-bit | `Caruspex-<version>-windows-x64.zip` | Draagbaar, uitpakken en starten. Heeft de WebView2-runtime nodig, die Windows 10 en 11 al hebben |
| macOS 13 en nieuwer, Apple Silicon | `Caruspex-<version>-macos.dmg` | Sleep de app naar Programma's |
| Linux, x86_64 | `Caruspex-<version>-linux-x86_64.AppImage` | `chmod +x` en starten |
| Debian en Ubuntu, 64-bit | `Caruspex-<version>-linux-amd64.deb` | Installeren met `sudo apt install ./Caruspex-<version>-linux-amd64.deb` |
| Android 8 en nieuwer (ARM, 64-bit) | `Caruspex-<version>-android-arm64.apk` | Open het bestand en sta de browser één keer toe onbekende apps te installeren. Android vraagt dat omdat de app niet uit de Play Store komt. |
| Alleen opdrachtregelprogramma | `caruspex_cli-<version>-windows-x64.zip`, `caruspex_cli-<version>-linux-x86_64.tar.gz`, `caruspex_cli-<version>-macos.tar.gz` | Voor scripts en servers, zonder interface |

De pakketten zijn nog niet ondertekend, daarom vraagt het systeem één keer om bevestiging. Windows: "Meer informatie", dan "Toch uitvoeren". macOS: na de eerste poging Systeeminstellingen, Privacy en beveiliging, "Open toch".

## Bouwen

Vereisten: de stabiele Rust-toolchain (edition 2024, Rust 1.94 of nieuwer), Node 26 met npm en Python 3 voor
de generatoren en vertaalcontroles. Op Linux de systeempakketten die de interface en de adapterverbindingen nodig hebben
(namen voor Debian en Ubuntu):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config
```

Windows heeft de C++-hulpmiddelen van Visual Studio nodig (workload "Desktop development with C++" van de [Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)) en de WebView2-runtime (onderdeel van Windows 10 en 11), macOS de opdrachtregelprogramma's van Xcode (`xcode-select --install`).

Installeer de afhankelijkheden van de interface één keer en bouw dan het opdrachtregelprogramma en de applicatie:

```bash
npm --prefix app ci
```

```bash
cargo build --release -p caruspex-cli
```

```bash
npm --prefix app run tauri -- build
```

`npm --prefix app run dev:app` start de applicatie met live herladen terwijl je eraan werkt. De
interface alleen, zonder het Tauri-venster, draait in een gewone browser met de ingebouwde demo-auto:

```bash
npm --prefix app run dev
```

Open `http://localhost:5287/?demo` om meteen met de demo-auto te verbinden. `?lang=de` kiest een taal en
`?theme=light` het lichte thema, bijvoorbeeld `?demo&lang=de&theme=light`. Zonder de Tauri-shell is er geen
toegang tot adapters, dus de browserversie kent alleen de demo-auto.

### Rechten voor de seriële poort op Linux

Om de adapter zonder `sudo` te gebruiken:

```bash
sudo usermod -aG dialout $USER
```

Meld je daarna af en weer aan.

## Build-uitvoer

| Uitvoer | Beschrijving |
|---|---|
| `target/release/caruspex` / `caruspex.exe` | De applicatie met de Tauri-interface (`tauri build` schrijft ook de installatieprogramma's en bundels naar `target/release/bundle/`) |
| `target/release/caruspex_cli` / `caruspex_cli.exe` | Scriptbaar opdrachtregelprogramma op dezelfde kern, zie [Opdrachtregelprogramma](#opdrachtregelprogramma) |

### Pakketten en releases

`bash tools/package.sh` bouwt de pakketten van het huidige systeem in `dist/`: het installatieprogramma en twee zips op
Windows (het installatieprogramma heeft [Inno Setup 6](https://jrsoftware.org/isinfo.php) nodig), de dmg en het opdrachtregelarchief
op macOS, de AppImage, de `.deb` en het opdrachtregelarchief op Linux. `bash tools/smoke_test.sh` installeert of
opent ze daarna zoals een gebruiker dat zou doen, start beide programma's en verwijdert ze weer. De CI doet beide bij elke run.

Een release komt van een tag. `bash tools/release.sh <version>` bereidt hem voor op een eigen branch zonder iets te pushen:
het zet de versie in `Cargo.toml` en `app/package.json`, maakt `changelog/<version>.md` (Duits en Engels),
voert de controles, tests, het verpakken en de smoke-test uit en ververst de README-schermafbeeldingen (`tools/screenshots.sh de` en
`tools/screenshots.sh en`). Nadat de pull request is samengevoegd, tag je `v<version>` en push je de tag. De CI bouwt alle
drie de systemen en publiceert de release met de pakketten en de lijst met wijzigingen.

De CI (`.github/workflows/build.yml`) voert eerst opmaak, de controle van de gegenereerde tabellen, de vertaalcontrole, de
interfacebuild en clippy uit op Linux, en test, verpakt en smoke-test daarna Windows, Linux en macOS.
Een tweede workflow (`.github/workflows/data-check.yml`) zoekt eens per maand naar nieuwe VIN-codes, voertuigen en DBC-bestanden
upstream en opent een issue met wat nieuw is.

## Tests

```bash
cargo test --workspace
```

Ongeveer 2.000 tests draaien in enkele minuten, allemaal zonder auto. Ze dekken de ELM327-antwoordparser, de decodering van foutcodes,
PID-conversie, voertuigprofielen en de VIN-decoder, de OBD-II- en UDS-diensten tegen de demo-auto,
volledige KWP1281- en KWP2000-sessies tegen gesimuleerde regeleenheden, ENET (HSFZ) en DoIP tegen nepgateways,
SLCAN en het J2534-pad tegen een nepdriver, opnamen en afspelen, en de analyse (gezondheidscheck, accutest,
boordcomputer, prestatietimer). De tests van het opdrachtregelprogramma draaien de gebouwde `caruspex_cli` en vergelijken de uitvoer met
de golden files in `crates/caruspex-cli/tests/golden/`, die bevatten wat de eerdere C++-versie voor dezelfde
commando's afdrukte, zodat elk verschil met het oude programma zichtbaar wordt.

De controles die de CI naast de tests uitvoert:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
python tools/i18n_rust.py --strict
```

```bash
npm --prefix app run build
```

De eerste twee zijn opmaak en lints. `tools/i18n_rust.py --strict` faalt als een tekst in de kern ontbreekt in
de vertaalbestanden of als een vertaling ontbreekt in een van de 20 talen; de interfacebuild controleert zijn eigen
teksten op dezelfde manier als `I18N_STRICT=1` is gezet. Voer `python tools/gen_dtc.py`, `gen_vehicles.py`, `gen_ecus.py` en
`gen_pids.py` uit om de gegenereerde tabellen te verversen; de CI faalt als ze afwijken van wat is ingecheckt.

## Uitproberen zonder auto

De snelste manier is de ingebouwde demo-auto: kies "Demo-auto" op de pagina Verbinden, of start met

```bash
target/release/caruspex --demo --language en
```

`caruspex --help` toont elke optie van de applicatie: `--tcp`, `--port`, `--bluetooth`, `--enet`, `--can`,
`--replay`, `--report`, `--language`, `--theme`, `--page`, `--shot` en `--size`.

De Python-simulator speelt ofwel de motor van de Audi A2 op de K-Line, ofwel, met `--can`, een CAN-auto met motor
en versnellingsbak (headers, ISO-TP, mode 06 en 09 per regeleenheid):

```bash
python tools/mock_elm327.py --can
```

Verbind daarna de applicatie (op Windows is het programma `target/release/caruspex.exe`):

```bash
target/release/caruspex --tcp 127.0.0.1:35000 --language en
```

Het opdrachtregelprogramma werkt ook tegen de simulator:

```bash
target/release/caruspex_cli read --tcp 127.0.0.1:35000
```

### Opdrachtregelprogramma

`caruspex_cli <command>` met `--demo`, `--tcp HOST[:PORT]`, `--port NAME [--baud N]`, `--enet HOST|auto`,
`--can SPEC` of `--replay FILE`:

| Commando | Wat het doet |
|---|---|
| `read` | Waarschuwingslampje, gereedheid en foutcodes, met de betekenis voor het merk als het VIN die verraadt |
| `vin` | VIN, wat het zegt (fabrikant, land, bouwjaar, controlecijfer) en de passende auto uit de catalogus |
| `freeze` | Elk freeze frame, één per opgeslagen fout |
| `lifetime` | Afstand, brandstof en draaitijd van de motor sinds de auto nieuw was, zoals nieuwe auto's in de EU die sinds 2021 moeten geven. Niet bevestigd: de opbouw van het antwoord is maar op één auto gecontroleerd |
| `health` | Gezondheidscheck: fouten, gereedheid, mode 06 en een live reeks (`--seconds N`, standaard 15) |
| `probe` | Adaptertest: wat de ELM327 echt is, welke commando's hij kent, heen-en-terugtijden |
| `uds` | UDS op CAN: identificatie en foutgeheugen van elke regeleenheid (`--ids A,B,...` voor je eigen adressen) |
| `custom` | Fabrikant- en eigen waarden van een ingebouwd pakket (`--pack NAME`) of een Torque-CSV (`--csv FILE`), eenmalig |
| `log` | Live waarden als CSV, regel voor regel in een bestand of naar de standaarduitvoer (`--pids 0C,0D`, `--every MS`, `--seconds N`), met na een dag even weinig geheugen als na een minuut |
| `pids` | De live waarden die de auto aanbiedt (modus 01) als CSV, of met `--json` als JSON. In de CSV staat geen VIN |
| `live`, `info`, `clear`, `ecus`, `ports`, `kklcheck` | Live-waarden, VIN en eerste freeze frame, wissen, alles per regeleenheid, seriële poorten, zelftest van de KKL-kabel |
| `enet`, `interfaces` | Zoekt BMW- en Mini-auto's en DoIP-auto's op het netwerk; toont de CAN-interfaces van deze computer (J2534-drivers, SocketCAN) |
| `mcp` | MCP-server: AI-programma's zoals Claude Desktop, Claude Code, VS Code of Cursor lezen de auto via Caruspex, zie [docs/mcp.md](docs/mcp.md) |
| `version`, `help` | Versie van het programma, de volledige lijst met commando's en opties |

`--json` drukt `read`, `clear`, `live`, `vin`, `health`, `probe`, `freeze`, `info`, `ecus`, `uds` en `custom` af als JSON voor scripts, `--record FILE`
slaat de hele sessie met de adapter op voor `--replay`, `--fast-timing` zet de adapter op agressieve adaptieve
timing, `-v` logt elk adaptercommando (naar stderr samen met `--json`). `caruspex_cli help` toont alles.
`--no-can` houdt een Toyota 4Runner uit 2003 of 2004 van CAN af (zelfs een poging kan de stabiliteitsregeling ontregelen).

```bash
target/release/caruspex_cli health --demo --json > health.json
```

De schermafbeeldingen op deze pagina komen van de demo-auto, gemaakt door de app zelf:
`--demo --page faults --shot shot.png --size 1440x920` opent een pagina, slaat na een paar seconden een afbeelding van het venster op
en sluit af (`tools/screenshots.sh` maakt de hele set).

## Projectstructuur

```
crates/caruspex-i18n/       Talen: Duits en Engels in de code, de andere 17 uit translations/
crates/caruspex-vehicles/   VIN-decoder en de voertuigcatalogus (merken, modellen, generaties, aansluitingen, bussen)
crates/caruspex-data/       Foutcodes, PID's, adressen van regeleenheden, koppeling van code aan component
crates/caruspex-link/       Wegen naar de adapter (serieel, TCP, Bluetooth LE), ELM327-driver, adaptertest
crates/caruspex-protocols/  OBD-II, UDS, KWP2000 en KWP1281 (K-Line, byte voor byte)
crates/caruspex-net/        BMW ENET (HSFZ), DoIP, SLCAN, GVRET, candleLight, SocketCAN, J2534 PassThru
crates/caruspex-record/     Opnamen en afspelen, eigen waarden (Torque-CSV, PID-pakketten), JSON-schrijver
crates/caruspex-analysis/   Gezondheidscheck, rijcyclusgids, boordcomputer, prestatietimer, accutest
crates/caruspex-demo/       De ingebouwde demo-auto: een ELM327 met gesimuleerde regeleenheden
crates/caruspex-local/      De lokale pipe of socket waarover de app haar verbinding uitleent aan caruspex_cli mcp
crates/caruspex-mcp/        De MCP-server voor AI-programma's (caruspex_cli mcp)
crates/caruspex-cli/        Het opdrachtregelprogramma, met zijn golden-file-tests
app/src/                    De interface: React 19 en TypeScript (pagina's, shell, state, rapport, i18n)
app/src-tauri/              De Tauri-applicatie: venster, commando's, updatecontrole, opdrachtregelopties
translations/               Gedeelde vertaalbestanden voor kern en interface, 20 talen
data/                       De voertuigcatalogus als met de hand onderhouden CSV, bronnen voor regeleenheden en PID's
tools/                      Generatoren, vertaalcontroles, scripts voor verpakken, release en schermafbeeldingen, ELM327-simulator
docs/                       Schermafbeeldingen van de README
packaging/                  Windows-installatiescript, Linux-desktopbestand, macOS-Info.plist
changelog/                  Releasenotities per versie, Duits en Engels
```

De database met foutcodes wordt gegenereerd: `tools/gen_dtc.py` breidt de regelmatige EOBD-codefamilies en de
samengestelde lijsten in `tools/dtc/` uit tot `crates/caruspex-data/src/generated/*.rs`. Voer het opnieuw uit na het wijzigen van de gegevens:

```bash
python tools/gen_dtc.py
```

De voertuigcatalogus werkt op dezelfde manier: bewerk de CSV-bestanden in `data/vehicles/` en voer dan uit

```bash
python tools/gen_vehicles.py
```

Adressen van regeleenheden en PID-pakketten hebben `tools/gen_ecus.py` en `tools/gen_pids.py`. Vertalingen worden beschreven
in [translations/TRANSLATING.md](translations/TRANSLATING.md); na het toevoegen van een tekst in de code
toont `python tools/i18n_rust.py` wat nog vertaald moet worden.

## Een opmerking over het wissen van codes

OBD mode 04 wist het foutgeheugen, het freeze frame en de gereedheidsmonitoren. Direct daarna
valt de auto door een uitlaatgassenkeuring totdat hij meerdere volledige rijcycli heeft voltooid, en een code waarvan de oorzaak
nog aanwezig is, komt na een korte rit terug. Wissen is geen reparatie.

<!-- people -->
## Bijdragers

Code, gegevens en vertalingen van:

<a href="https://github.com/SenseiIssei"><img src="https://github.com/SenseiIssei.png?size=96" width="48" height="48" alt="SenseiIssei" title="SenseiIssei"></a>
<a href="https://github.com/lkusinski"><img src="https://github.com/lkusinski.png?size=96" width="48" height="48" alt="lkusinski" title="lkusinski"></a>
<a href="https://github.com/davidelang"><img src="https://github.com/davidelang.png?size=96" width="48" height="48" alt="davidelang" title="davidelang"></a>
<a href="https://github.com/a0548499477"><img src="https://github.com/a0548499477.png?size=96" width="48" height="48" alt="a0548499477" title="a0548499477"></a>
<a href="https://github.com/iceyy-y"><img src="https://github.com/iceyy-y.png?size=96" width="48" height="48" alt="iceyy-y" title="iceyy-y"></a>
<a href="https://github.com/mhdwasi"><img src="https://github.com/mhdwasi.png?size=96" width="48" height="48" alt="mhdwasi" title="mhdwasi"></a>
<a href="https://github.com/matt2005"><img src="https://github.com/matt2005.png?size=96" width="48" height="48" alt="matt2005" title="matt2005"></a>
<a href="https://github.com/peter9811"><img src="https://github.com/peter9811.png?size=96" width="48" height="48" alt="peter9811" title="peter9811"></a>
<a href="https://github.com/MauroKinjuk"><img src="https://github.com/MauroKinjuk.png?size=96" width="48" height="48" alt="MauroKinjuk" title="MauroKinjuk"></a>
<a href="https://github.com/janokary"><img src="https://github.com/janokary.png?size=96" width="48" height="48" alt="janokary" title="janokary"></a>
<a href="https://github.com/pgibertini"><img src="https://github.com/pgibertini.png?size=96" width="48" height="48" alt="pgibertini" title="pgibertini"></a>

[SenseiIssei](https://github.com/SenseiIssei) · [lkusinski](https://github.com/lkusinski) · [davidelang](https://github.com/davidelang) · [a0548499477](https://github.com/a0548499477) · [iceyy-y](https://github.com/iceyy-y) · [mhdwasi](https://github.com/mhdwasi) · [matt2005](https://github.com/matt2005) · [peter9811](https://github.com/peter9811) · [MauroKinjuk](https://github.com/MauroKinjuk) · [janokary](https://github.com/janokary) · [pgibertini](https://github.com/pgibertini)

Meldingen van echte auto's en computers die tot een verbetering leidden: [harrifi](https://github.com/harrifi), [FranzBranntvino](https://github.com/FranzBranntvino), [rb9b45n62s-spec](https://github.com/rb9b45n62s-spec), [San0M](https://github.com/San0M), [tolgakurtuluss](https://github.com/tolgakurtuluss), [xiaolong100](https://github.com/xiaolong100), [Frosty-Teh-Snowman](https://github.com/Frosty-Teh-Snowman), [pgibertini](https://github.com/pgibertini)
<!-- /people -->

<!-- legal -->
## Veiligheid en aansprakelijkheid

Caruspex is een vrij hobbyproject en komt zonder enige garantie, zoals de [MIT-licentie](LICENSE) zegt. Gebruik is op eigen risico.

- Bedien het nooit tijdens het rijden. Stel het in terwijl de auto stilstaat; een passagier kan de live-waarden in de gaten houden.
- Fouten wissen, actuatortests en basisinstellingen laten de auto iets doen. Caruspex vraagt vóór elk daarvan om bevestiging; doe ze alleen met de auto stilstaand en beveiligd, en alleen bij voertuigen waaraan je mag werken.
- Caruspex vervangt geen garage. Een foutcode noemt een symptoom, niet altijd de oorzaak. Remmen, airbags, stuurinrichting en alles wat voor de veiligheid telt, horen in deskundige handen.
- Wissen is geen reparatie. Gewiste fouten en teruggezette gereedheidstests kunnen een emissietest of APK laten mislukken.
- Caruspex verandert de kilometerstand, de startonderbreker, sleutels, emissiebeheer of een tachograaf niet, en het project neemt geen bijdragen aan die dat doen. Knoeien met kilometertellers, emissiebeheer of tachografen is in veel landen verboden.

## Merken

Namen van autofabrikanten, modellen, adapters, programma's en normen (bijvoorbeeld Volkswagen, Audi, BMW, Mercedes-Benz, Tesla, OBDLink, ELM327, VCDS of ISTA) zijn merken van hun respectieve eigenaars. Ze staan er alleen om te zeggen met welke auto's, adapters en interfaces Caruspex werkt. Caruspex is een onafhankelijk project en is niet verbonden aan, goedgekeurd door of gesponsord door een autofabrikant, adapterfabrikant of softwareleverancier. De app en deze repository gebruiken geen logo's van deze bedrijven.

## Licentie en bronnen

De code valt onder de MIT-licentie, zie [LICENSE](LICENSE). De bibliotheken in de programma's en hun licenties staan in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); de app toont ze bij de instellingen. Gegevens die in de programma's zijn ingebouwd:

- Fabrikantwaarden voor ongeveer 640 voertuigen, omgezet uit [OBDb](https://github.com/OBDb), onder CC BY-SA 4.0 zoals OBDb: los van de code in [data/obdb](data/obdb) met de licentie en de lijst van bronnen ([ATTRIBUTION.md](data/obdb/ATTRIBUTION.md)).
- CAN-signaaldefinities uit [opendbc](https://github.com/commaai/opendbc) (comma.ai) en [model3dbc](https://github.com/joshwardell/model3dbc), MIT-licentie ([data/opendbc](data/opendbc), [data/tesla](data/tesla)).
- Accuwaarden voor de Hyundai Ioniq en Kona, de Kia e-Niro, de Nissan Leaf en de Renault Zoe volgens OBDb (CC BY-SA 4.0, net als deze pakketten), het [Open Vehicle Monitoring System](https://github.com/openvehicles/Open-Vehicle-Monitoring-System-3) en [evDash](https://github.com/nickn17/evDash) (beide MIT): [data/pids](data/pids) ([ATTRIBUTION.md](data/pids/ATTRIBUTION.md)).
- Motorcodes uit Wikipedia-artikelen, CC BY-SA 4.0 ([data/engines](data/engines), met artikel en versie in elke regel).
- Fabrikantcodes van het VIN, gecontroleerd met [NHTSA vPIC](https://vpic.nhtsa.dot.gov) (publiek domein) en [Wikidata](https://www.wikidata.org) (CC0); de codes die alleen de [WMI-lijst op Wikibooks](https://en.wikibooks.org/wiki/Vehicle_Identification_Numbers_%28VIN_codes%29/World_Manufacturer_Identifier_%28WMI%29) kent, vallen onder CC BY-SA 4.0 en staan apart in [data/wmi](data/wmi). Modellen uit het VIN komen uit tellingen in de open voertuigregisters van Nieuw-Zeeland (NZTA Waka Kotahi), Finland (Traficom), Oekraïne (ministerie van Binnenlandse Zaken) en Spanje (DGT), CC BY; framenummers van auto's voor Japan ook uit de lijsten van het Japanse ministerie van Verkeer [MLIT](https://www.mlit.go.jp/jidosha/), bewerkt, Public Data License 1.0.
- Afmetingen van voertuigen uit [Wikidata](https://www.wikidata.org) / [RDW Open Data](https://opendata.rdw.nl), CC0.
- Chinese, Japanse en Koreaanse namen van merken en modellen uit [Wikidata](https://www.wikidata.org), CC0; traditionele en vereenvoudigde tekens uit de [Unihan-database](https://www.unicode.org/reports/tr38/), Unicode License V3.
- Lettertypen onder de SIL Open Font License 1.1: JetBrains Mono ([OFL.txt](resources/fonts/OFL.txt)), Inter ([OFL-Inter.txt](resources/fonts/OFL-Inter.txt)), Plus Jakarta Sans ([OFL-PlusJakartaSans.txt](resources/fonts/OFL-PlusJakartaSans.txt)).
<!-- /legal -->
