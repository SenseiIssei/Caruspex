<!-- en: cf380211 -->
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

## De klok van de demo-auto

Gestart met `--demo-clock` laat de app de demo-auto of een opname lopen op één klok die je kunt besturen. Zonder de
optie werkt de app zoals voorheen. Een zo gestarte instantie biedt geen echte adapters en geen netwerkverbindingen.

```bash
caruspex --demo-clock
caruspex --demo-clock --demo-vehicle j1850-vpw@7 --demo-rate 2
caruspex --demo-clock --replay drive.jsonl --replay-pacing realtime
```

Het voertuig of de opname wordt gekozen met `--demo-vehicle`, `--demo`, `--demo-pack` of `--replay`, of in een
startconfiguratiebestand dat met `--demo-config` wordt opgegeven. Alleen dat ene wordt op de pagina **Verbinden**
aangeboden. Het blijft bij het verbreken in het geheugen, zodat opnieuw verbinden dezelfde run op de huidige tijd
voortzet.

De titelbalk toont de looptijd. Hij opent het tijdbedieningspaneel, dat de klok pauzeert zolang het open is. Het paneel
toont de voorinstelling en de tijdinstellingen en biedt:

- het tempo: een getalveld, de knoppen 0.25, 0.5, 1, 2 en 10, en **Zo snel mogelijk**;
- **Pauzeren** en **Hervatten**;
- vooruitspoelen met een aantal seconden of tot een looptijd, waarbij elke gebeurtenis onderweg wordt uitgevoerd;
- springen met een aantal seconden, dat vooruitgaat zonder de gebeurtenissen ertussen uit te voeren en de simulatie vervormt.

| Optie | Wat hij doet |
|---|---|
| `--demo-rate <r>` of `--demo-rate max` | het begintempo, of zo snel mogelijk |
| `--demo-preset <name>` | een van `realistic`, `measure`, `deterministic`, `detailed-instant`, `collapsed`, `sequencing-only` |
| `--demo-sim-latency none\|grouped\|per-item` | hoe de simulator zijn antwoorden van tijdstempels voorziet |
| `--demo-app-processing real\|encoded\|zero` | gemeten, vaste of geen tijd voor verwerking in de app |
| `--demo-idle paced\|skip` | inactieve tijd afwachten, of direct naar de volgende gebeurtenis gaan |
| `--demo-start-date <date>` | de kalenderdatum van looptijd 0 |
| `--demo-script <file>` | opdrachten van de testomgeving op gegeven looptijden uitvoeren |
| `--demo-record-costs <file>` | de gemeten verwerkingstijden naar een bestand schrijven, bij echte verwerking |
| `--demo-log-scheduling` | het planningslogboek van de simulator schrijven |
| `--demo-debug-clock-events` | alleen voor foutopsporing van de klok van de app: stuur elke klokgebeurtenis. Zeer uitgebreid en genereert veel gegevens; standaard uit |
| `--replay-pacing realtime\|fast` | de aanvankelijke weergave van een opname |

Het opdrachtregelprogramma voert dezelfde scripts van de testomgeving uit met `caruspex_cli log --demo-clock --demo-script <file>` en legt kosten vast met `--demo-record-costs <file>`. Het heeft geen venster en weigert scriptopdrachten die het tijdbedieningspaneel bedienen. Als een scriptopdracht mislukt, stopt het opdrachtregelprogramma met een fout.

Normaal stuurt de app geen `demo_clock`-gebeurtenissen. De interface leest vijf keer per seconde de huidige
toestand van de klok. Gebruik `--demo-debug-clock-events`, of `"debug_clock_events": true` in het
startconfiguratiebestand van `--demo-config`, alleen om te ontdekken waarom de klok zich verkeerd gedraagt. Deze
modus voor foutopsporing is zeer uitgebreid en genereert veel gegevens. Hij staat standaard uit. Het
opdrachtregelprogramma accepteert hetzelfde configuratieveld, maar schrijft geen klokgebeurtenissen.

Tijdens het afspelen van een opname toont hetzelfde paneel het nummer van de doorgang. Weergave in echte tijd loopt op
tempo 1, snelle weergave zo snel mogelijk, en elk ander tempo kan worden gekozen. De opname stelt de klok niet in: haar
antwoorden worden op de looptijd gepland, en als een doorgang eindigt begint de volgende.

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

### Een pakket starten zonder de pagina

| Opdrachtregel | App | Wat het doet |
|---|---|---|
| `--demo-pack <id or path>` | `CARUSPEX_DEMO_PACK=<id or path>` | laadt een ingebouwd pakket of een bestand |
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
- **Grenzen**: een bestand is hooguit 1 MB. Onbekende velden, waarden die in een kring naar elkaar verwijzen en ketens van meer
  dan 16 waarden worden geweigerd. Elke fout wordt met zijn plek genoemd, bijvoorbeeld `signals.fuel.then[1].clamp`.
