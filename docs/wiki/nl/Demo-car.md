<!-- en: 26a48e48 -->
# Demo-auto

De demo-auto zit in Caruspex ingebouwd. Het is een gesimuleerde adapter met een gesimuleerde auto erachter, zodat je elke
pagina kunt proberen zonder auto, adapter of internet.

## Starten

- In de app: **Verbinden**, daarna **Demo-auto**.
- Vanuit een terminal: `caruspex --demo`, of met het opdrachtregelprogramma `caruspex_cli read --demo`.

## Wat hij simuleert

- Een moderne benzineauto op CAN die start, stationair warmdraait en daarna een rit herhaalt: optrekken, rijden, remmen,
  stilstaan.
- Een motor- en een versnellingsbakregeleenheid met opgeslagen fouten en fouten in afwachting, freeze frame,
  gereedheidsmonitoren en componenttests.
- ABS, airbag, instrumentenpaneel en klimaatregeling, die net als in een echte auto alleen via UDS antwoorden.
- Wissen: de fouten verdwijnen en de gereedheidsmonitoren beginnen bij nul, net als in het echt.
- Een vrachtwagen met vijf regeleenheden op SAE J1939.
- Voor de KKL- en BMW-pagina's staan er gesimuleerde auto's in de poortlijst: een Audi A2, een BMW E46 en een BMW E60.

De auto is verzonnen. Zijn fouten en waarden zeggen niets over een echt model.

## Voor ontwikkelaars

| Schakelaar | Wat die doet |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` of `obdlink-ex` | de demo-adapter antwoordt als een OBDLink met zijn extra netwerken |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | trekt na die tijd de kabel eruit, om te zien hoe een verbroken verbinding eruitziet |

Een echte sessie kun je op dezelfde manier afspelen, zie [opnames](Reports-and-recordings.md#recordings).

## Voertuigpakketten

In plaats van de ingebouwde auto kan de demo een voertuigpakket laden. Dat is een JSON-bestand dat een auto beschrijft:
protocol, regeleenheden, waarden, VIN en fouten. Het is bedoeld voor mensen die Caruspex testen of erop voortbouwen.

Kies op de pagina **Verbinden** de demo-auto en daarna het pakket in de lijst eronder. Het veld **Startwaarde** neemt een getal of `random`.
Dezelfde startwaarde herhaalt een doorloop.

| Ingebouwd pakket | Wat het is |
|---|---|
| `j1850-pwm-no-vin` | J1850 PWM, geen VIN, brandstofniveau alleen via het eigen verzoek van de fabrikant |
| `j1850-vpw` | J1850 VPW met VIN en brandstofniveau |
| `iso9141-no-vin` | ISO 9141-2, geen VIN, maar een paar waarden |
| `can29-two-units` | CAN met 29 bits, twee eenheden antwoorden op hetzelfde verzoek |
| `kwp-fast` | KWP2000 met fast init |
| `multi-ecu-legacy` | J1850 VPW, de antwoorden van twee eenheden botsen |
| `refuel-and-disconnect` | op een vast moment wordt de tank gevuld en valt de verbinding weg |
| `intermittent-faults` | fouten en stiltes die bij toeval komen |
| `wrong-fuel-sender` | CAN, een tankgever die 75 % meldt bij een werkelijk niveau van 50 %, met klotsen, en het verbruik op 015E |
| `random-drive-car` | CAN, een auto waarvan de rijroute en de natuurkunde willekeurig zijn en als formules zijn geschreven |
| `tank-sim-random-van` | J1850 PWM, een bestelwagen met een willekeurige tank en willekeurige tankbeurten en realistische ruis; brandstofniveau alleen via 2216C1 |
| `tank-sim-random-van-low-noise` | J1850 PWM, dezelfde bestelwagen met weinig ruis |

### Een pakket starten zonder de pagina

| Opdrachtregel | App | Wat het doet |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | laadt een ingebouwd pakket of een bestand |
| `--demo-variant <name>` | | past een benoemde variant van het pakket toe (herhaalbaar) |
| `--demo-seed <number or random>` | `CARUSPEX_DEMO_SEED=<number or random>` | stelt de startwaarde in |
| `--accept-pack-problems` | `CARUSPEX_DEMO_PACK_ACCEPT_PROBLEMS=1` | herstelt kleine foutjes in het pakket en somt ze op |

### Een pakket uit je eigen opname

`caruspex_cli pack-from-recording <recording> -o <pack.json>` maakt van een [opname](Reports-and-recordings.md#recordings) een
pakket dat antwoordt zoals de opgenomen auto.

- Het VIN, serienummers, werkplaatscodes en adressen worden vervangen door verzonnen waarden. Met `--include-vin` blijven ze staan.
- Het overzicht toont elke vervangen waarde naast het origineel. Houd het voor jezelf.
- Een bestaand bestand wordt alleen vervangen met `--force`. De opname wordt nooit gewijzigd.

### Een pakket schrijven

- **Waarden** kunnen vast zijn, de ingebouwde rit volgen, of een helling, een curve, trappen, een reeks of ruis zijn. Een `sequence`
  gaat bij elke uitlezing een stap verder; met `repeat` false blijft die op de laatste waarde staan.
- **Gebeurtenissen** komen op een vast moment (`at_s`), na een aantal verzoeken (`at_request`) of bij toeval (`chance_per_request`,
  `rate_per_minute`, begrensd door `cooldown_s`, `max_times`, `after_s` en `before_s`). Ze verbreken de verbinding, leggen een
  eenheid stil of veranderen zijn fouten.
- **Botsingen**: `collision` laat een antwoord binnenkomen als `data_error`, `garbled` of `duplicate`.
- **Na een onderbreking** door een gebeurtenis gaat opnieuw verbinden verder met dezelfde doorloop. Verbreek je zelf de verbinding
  of kies je een ander pakket of een andere startwaarde, dan begint die opnieuw.
- **Een doorloop herhalen**: gebeurtenissen die op tijd gaan, kunnen op een langzamere computer een ander verzoek raken.
- **Notities (`note`)**: elk object in een pakket kan een tekenreeks `"note"` hebben, een opmerking voor wie het pakket leest. Die wordt niet opgeslagen, verandert niets terwijl het pakket draait, wordt niet in de app getoond en niet vertaald. Andere onbekende velden worden nog steeds gemeld.
- Volgens afspraak heten tussensignalen die niet horen bij wat de auto meldt `tmp_<deel>_...`, waarbij `<deel>` het deel van het pakket noemt waar ze bij horen, zoals `tmp_trip_`, `tmp_tank_` of `tmp_noise_`, en de signalen van elk deel staan in het bestand bij elkaar. Een tussensignaal dat maar door één formule wordt gelezen, wordt bij het laden van het pakket in die formule ingevoegd.
- In `random-drive-car` zijn `starts` (motorstarts tot nu toe) en `litres_used` (brandstof verbruikt sinds het begin van de doorloop) bedoeld om tijdens het testen te bekijken; niets in het pakket leest ze.
- **Grenzen**: een bestand is hooguit 1 MB. Onbekende velden, waarden die in een kring naar elkaar verwijzen en ketens van meer
  dan 16 waarden worden geweigerd. Elke fout wordt met zijn plek genoemd, bijvoorbeeld `signals.fuel.then[1].clamp`.
