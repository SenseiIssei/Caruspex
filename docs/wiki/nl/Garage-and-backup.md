<!-- en: 52865af6 -->
# Garage en back-up

Elke auto die Caruspex gezien heeft, krijgt een plek in de **Garage**, meestal herkend aan zijn VIN. Alles blijft op je apparaat.

## Wat een auto heeft

| Tabblad | Wat erin staat |
|---|---|
| Verloop | elke controle met score, fouten en kilometerstand; een waarschuwing als de kilometerstand is gedaald |
| Onderhoud | wat wanneer aan de beurt is, op afstand of tijd; **Voor de agenda** slaat de data op als bestand voor je telefoon of computer |
| Ritten | de ritten van de boordcomputer |
| Tankboek | tankbeurten; twee volle geven het echte verbruik |
| Scans | de laatste scans van alle regeleenheden en wat er daartussen veranderd is |
| Componenttests | hoe dicht de eigen tests van de auto in de loop van de tijd bij hun grenzen komen |
| Opmerking | alles wat je wilt onthouden, de tankinhoud, en de brandstof en cilinderinhoud die de boordcomputer gebruikt |
| Kalibratie | curves van deze auto en de meetgegevens die daarvoor zijn verzameld |

## Auto's zonder VIN

Veel oudere auto's geven geen VIN door. Caruspex herkent ze aan andere dingen, bijvoorbeeld aan het serienummer van de
motorregeleenheid. Is het niet zeker, dan vraagt het je.

- **Auto zonder VIN toevoegen** maakt zo'n auto met de hand aan.
- **Deze adapter blijft vast in dit voertuig** koppelt een adapter aan één auto. Dat helpt als de auto helemaal niets doorgeeft.
- Was het de verkeerde auto, dan zet **Dit is niet dit voertuig: als nieuwe auto opslaan** het recht.
- Kies het model op de startpagina. Storingsteksten en extra waarden richten zich dan daarnaar, ook de volgende keer.

## Back-up

1. **Back-up van garage maken** slaat alles op in één JSON-bestand.
2. **Back-up laden** voegt de auto's uit zo'n bestand toe. Het verwijdert niets, en een auto die in beide staat,
   wordt samengevoegd. Voor een auto die al in de garage staat, worden de tankgrootte en de bron ervan, de brandstof en de cilinderinhoud uit de back-up hersteld. Als er een verschilt, toont Caruspex de wijzigingen en vraagt het om bevestiging voordat ze worden vervangen. Annuleren laadt niets. Als de back-up voor een ervan geen geldige waarde heeft, houdt de auto zijn huidige waarde en laat Caruspex je dat weten.

Zo neem je je garage ook mee naar een andere computer. Het bestand bevat volledige VIN's en je notities, dus zet het niet
openbaar online.

**Verwijderen** wist één auto met zijn geschiedenis. Dat kan niet ongedaan worden gemaakt.

## Waar de bestanden staan

**Opslaglocatie openen** in de instellingen opent de map. De garage is één bestand, `garage.json`. Kan het niet geopend
worden, bijvoorbeeld omdat een back-upprogramma het vasthoudt, dan zegt Caruspex dat en probeert het opnieuw. Is het
beschadigd, dan wordt het niet overschreven, en de laatste drie kopieën worden bewaard.

## Kalibratie

Sommige sensoren meten iets dat samenhangt met de waarde die je wilt zien, en een curve rekent het ene om in het andere: de stand van de vlotter van de tankgever in de brandstof in de tank, de accuspanning in de resterende lading, of de spanning van een temperatuursensor in de temperatuur. `INTERP(expr:'name')` in een vergelijking leest zo'n curve uit een tabel met een naam van de auto, waarvan de punten anders met de hand in `garage.json` moeten worden ingevoerd.

Het tabblad **Kalibratie** van een auto verzamelt de meetgegevens waaruit zo'n curve kan worden bepaald. Elke auto kan meerdere curves hebben, opgeslagen in `calibration/<car>/<curve>/` naast `garage.json`.

- **Curves.** Voeg een curve toe vanuit een sjabloon (brandstofniveau, acculading, temperatuur of druk, eigen sensor) en wijzig de instellingen: de naam van de tabel, de sensor van de x-as met verzoek, pakket en header, de uitvoereenheid, of de curve stijgt of daalt, een optioneel betrouwbaar bereik voor sensoren met dode zones, een optionele flowsensor waarvan de waarden over de tijd worden opgeteld (brandstofverbruik per tijd of accustroom), een optionele capaciteit zoals de tankinhoud, en welke manieren van opnemen de curve gebruikt. Het sjabloon voor het brandstofniveau neemt de bron van het brandstofniveau en de tankinhoud van de auto over. De sensoren van een curve die al meetgegevens heeft, kunnen niet worden gewijzigd, zodat gegevens van verschillende sensoren niet worden gemengd; maak in plaats daarvan een andere curve aan.
- **Gegevensverzameling.** Verzamelen tijdens het rijden en het bewaren van de ruwe waarden staan uit tot je ze voor een curve aanzet. De statusregel zegt of er gegevens worden verzameld, en het tabblad laat zien hoeveel van de 8 MiB opslag van de auto in gebruik is. Is de opslag vol, dan pauzeert het verzamelen en biedt het tabblad aan de meetgegevens van één curve te verwijderen.
- **Met de hand opnemen.** Begeleide gemeten stappen: start een sessie, wacht tot de waarde rustig is, neem de startwaarde over, voeg een gemeten hoeveelheid toe, zoals de liters aan de pomp, en neem de volgende rustige waarde op, zo vaak als nodig. Referentiepunten: wacht tot de waarde rustig is en voer de bekende werkelijke waarde in. Beide werken ook als verzamelen tijdens het rijden uit staat. Daarvoor moet de gekozen auto verbonden zijn.
- **Verzamelde gegevens.** De meetgegevens staan per soort: ritten, tot rust gekomen stops, gemeten stappen en referentiepunten. Elk kan worden uitgesloten, weer opgenomen of verwijderd. De gegevens van één curve kunnen als JSON of JSONL worden geëxporteerd, wat genoeg is om zelf een curve te bepalen en als tabel in te voeren.

Tijdens het rijden legt de verzamelaar de sensorwaarde vast voordat een curve wordt toegepast, en slaat korte stukken rijdend rijden op en, apart, stops waarop de waarde tot rust is gekomen. Opgeslagen meetgegevens hebben geen datum, positie of VIN. Demo- en herhalingsverbindingen lezen of schrijven nooit de kalibratiegegevens van een auto. **Alle gegevens verwijderen** verwijdert ook de kalibratiegegevens.

Het verzamelen loopt op de achtergrond van de app zodra de auto is verbonden, ongeacht welke pagina open staat. Op Android start Caruspex tijdens actief verzamelen ook een voorgrondservice met een stille doorlopende melding, zodat het verzamelen doorgaat wanneer je van app wisselt of het scherm uitzet; de service stopt bij het verbreken van de verbinding of het uitschakelen van het verzamelen. Android 13 en nieuwer vragen eenmalig om meldingsrechten om de doorlopende melding te tonen. Een gestarte tripcomputer houdt de service op dezelfde manier actief, en de service blijft actief zolang het verzamelen of de tripcomputer hem nodig heeft. De instelling **Op de achtergrond blijven werken** regelt de service en staat standaard aan.

## Reserve onder leeg

De meter staat op leeg voordat de tank leeg is. Caruspex onthoudt hoeveel er daarna hooguit nog kwam. Beide waarden staan op het notitietabblad van de auto, en een back-up bevat ze. Controleer na een wijziging van de meterstand bij leeg of van de bron van het brandstofniveau of de reserve nog klopt.

Dit is geen garantie. De auto kan eerder stilvallen, en een brandstofpomp die droogloopt gaat kapot. Tank op tijd.
