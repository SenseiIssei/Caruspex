<!-- en: b21ffc04 -->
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
- **Een curve berekenen.** De kaart **Curve berekenen en gebruiken** toont de gebruikte tabel en het berekende voorstel als curvebeeld, en voor curves waarvan invoer en uitvoer dezelfde eenheid hebben ook een afwijkingsbeeld (gecorrigeerde waarde min sensorwaarde). De y-as loopt van -35 % tot +10 %, en een waarde onder 0 betekent dat de meter hoger aanwijst dan de gecorrigeerde waarde. Delen van het bereik zonder gegevens zijn gestippeld getekend. De kaart toont de betrouwbaarheid van het voorstel als getal op 100 (goed, redelijk of voorlopig), welk deel van het bereik gegevens heeft, en de geschatte capaciteit als die er is. Kies een berekeningsmethode uit de methoden die de verzamelde gegevens toelaten, of laat die op automatisch staan, en druk op **Nu berekenen**. **Curve aan het einde van elke rit berekenen** staat uit tot je het aanzet; dan berekent het einde van elke rit op de achtergrond een nieuw voorstel. Een voorstel verandert de gebruikte tabel nooit uit zichzelf.
- **Een curve gebruiken.** **Deze curve gebruiken** vraagt één keer om bevestiging, zegt dat de functie experimenteel is en schrijft het voorstel naar de tabel van de curve in de Garage. Een tabel die er eerder was, bijvoorbeeld met de hand ingevoerd, blijft als kopie bewaard. **Verwerpen** gooit het voorstel weg en laat de gebruikte tabel zoals die is. **Terug naar vorige tabel** zet de bewaarde kopie terug, of **Terug naar onbewerkte sensorwaarde** verwijdert de tabel als er eerder geen was. Als de tabel handmatig is bewerkt nadat de curve is toegepast, wordt eerst om bevestiging gevraagd voordat een ander voorstel wordt gebruikt, naar de vorige tabel wordt teruggegaan of de curve wordt verwijderd; als je doorgaat, blijft de bewerkte tabel in de Garage bewaard onder een naam zoals `fuel_level_saved_1`. Als je een curve verwijdert die in gebruik is, wordt de tabel van vóór de curve hersteld. Als het opslaan mislukt, verandert er niets.
- **Het brandstofniveau 012F.** Zolang een brandstofcurve wordt gebruikt, wordt het brandstofniveau 012F gelezen van de sensor van die curve en door de gebruikte tabel gestuurd, zodat 012F het deel van de volle tank toont. De sensor is die welke in de curve is opgeslagen, bijvoorbeeld een fabrikantwaarde, of 012F zelf. De waarden die voor de auto zijn opgeslagen, worden niet gewijzigd. **Deze curve gebruiken** wordt geweigerd, en er wordt niets geschreven, als een waarde als standaardwaarde voor het brandstofniveau wordt gebruikt en een andere waarde leest dan de sensor van de curve; de melding noemt die waarde. Wordt zo'n waarde later ingesteld, terwijl de curve wordt gebruikt, dan toont 012F die waarde in plaats van de curve, en de kaart **Curve berekenen en gebruiken** zegt dat de gebruikte brandstofcurve niet voor 012F wordt gebruikt en waarom. De kaart zegt dat ook als de sensor van de curve niet als bron voor 012F kan worden gelezen, voor de auto is uitgeschakeld of niet wordt gelezen, als de tabel van de curve niet meer in de Garage staat, of als een andere gebruikte brandstofcurve die is die 012F volgt. **Terug naar vorige tabel** (of **Terug naar onbewerkte sensorwaarde**) zet de bewaarde kopie terug, of verwijdert de tabel als er eerder geen was, en gebruikt de curve niet meer voor 012F. 012F wordt dan weer zoals eerder gelezen: van de waarde die als standaardwaarde ervoor wordt gebruikt, van de brandstofbron die voor de auto is gevonden, of van de eigen 012F van de auto. Een curve die geen brandstofcurve is, zoals een accurve, verandert 012F niet.
- **Berekenen zonder de app.** Het opdrachtregelprogramma kan een curve uit een geëxporteerd bestand bepalen zonder de app: `caruspex_cli calibrate export.json`. Het toont de bepaalde tabel en de kwaliteitsscore op 100. `--method` kiest de methode, `--trusted-min` en `--trusted-max` vervangen het vertrouwde bereik, `--json` toont het resultaat als JSON, `--chart file.svg` schrijft de curve- en afwijkingsbeelden, en `--animate file.html` schrijft een animatie van hoe de curve verandert naarmate er meetgegevens bijkomen. `--reference curve.json` legt een bekende curve over de beelden, alleen op het laatste beeld van de animatie tenzij `--reference-all-frames` is opgegeven.

Tijdens het rijden legt de verzamelaar de sensorwaarde vast voordat een curve wordt toegepast, en slaat korte stukken rijdend rijden op en, apart, stops waarop de waarde tot rust is gekomen. Opgeslagen meetgegevens hebben geen datum, positie of VIN. Demo- en herhalingsverbindingen lezen of schrijven nooit de kalibratiegegevens van een auto. **Alle gegevens verwijderen** verwijdert ook de kalibratiegegevens.

Het verzamelen loopt op de achtergrond van de app zodra de auto is verbonden, ongeacht welke pagina open staat. Op Android start Caruspex tijdens actief verzamelen ook een voorgrondservice met een stille doorlopende melding, zodat het verzamelen doorgaat wanneer je van app wisselt of het scherm uitzet; de service stopt bij het verbreken van de verbinding of het uitschakelen van het verzamelen. Android 13 en nieuwer vragen eenmalig om meldingsrechten om de doorlopende melding te tonen. Een gestarte tripcomputer houdt de service op dezelfde manier actief, en de service blijft actief zolang het verzamelen of de tripcomputer hem nodig heeft. De instelling **Op de achtergrond blijven werken** regelt de service en staat standaard aan.
