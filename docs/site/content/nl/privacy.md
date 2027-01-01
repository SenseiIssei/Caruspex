# Privacy

Caruspex werkt op je computer. Het heeft geen account, geen cloud en geen tracking.

## Wat wordt opgeslagen

Alles blijft op je computer:

| Wat | Wanneer | Waar |
|---|---|---|
| Instellingen | altijd | de instellingenmap van je systeem (de knop **Opslaglocatie openen** in de instellingen laat die zien) |
| Garage: VIN, auto, controles, kilometerstanden, de laatste tien scans van alle regelapparaten (onderdeelnummers, softwareversies, foutcodes), de laatste twintig resultaten van de componenttests (modus 06), de laatste werkende verbinding, waaraan auto's zonder VIN te herkennen zijn (serienummer en software van de regelapparaten), adapters die je aan een auto hebt gekoppeld | na het verbinden van een auto | naast de instellingen, in de gegevensmap van Caruspex |
| Wat Caruspex in een auto heeft geschreven (voorlopig alleen de demo-auto): tijd, VIN, onderdeelnummer van de regeleenheid, oude en nieuwe waarde, foutcodes ervoor en erna | alleen als je iets laat schrijven | de map `writes` naast de garage |
| Opnames en CSV-bestanden | alleen als je ze start | waar je ze opslaat |
| De laatste minuten van de live-waarden, hooguit tien | terwijl je live-waarden meet | alleen in het geheugen, tot de volgende auto verbonden is of Caruspex wordt gesloten |
| Agendabestand met de onderhoudsdata: naam van de auto, onderhoud met de notities, zonder VIN | alleen als je het opslaat | waar je het opslaat |
| Logbestand | alleen als je het in de instellingen aanzet | het pad dat je kiest |
| Crashrapporten | alleen als Caruspex crasht | de map `crash-reports` naast de garage |
| Probleemrapporten | alleen als een melding op internet moet wachten, en de nummers van de verstuurde meldingen | de map `problem-reports` naast de garage |
| Eigen livewaarden | alleen als je een lijst importeert | `custom_pids.csv`, `kept_values.json`, naast de instellingen |
| Testrapporten van de eerste KKL-test | alleen als je er een opslaat | de map `test-reports` in de map met instellingen; het VIN en het nummer van de startonderbreker worden ingekort, tenzij je het vakje aanvinkt |
| Kalibratiegegevens van een sensor | alleen als je in de garage een curve toevoegt | de map `calibration` naast `garage.json`, zonder datum, positie of VIN |

Je kunt elk van deze bestanden op elk moment verwijderen. Op de telefoon kan de reservekopie van het systeem (Google, iCloud) een kopie bevatten.

## Wat wordt verstuurd

Bij elke installatie, ook na een update vanaf een oudere versie, vraagt Caruspex één keer of het naar updates moet zoeken. Pas na een ja vraagt het aan GitHub of er een nieuwere versie is, bij het starten en daarna elke zes uur zolang het draait. Daarbij wordt niets over jou of de auto meegestuurd. Zonder ja gaat er geen verzoek naar GitHub. Je kunt dit altijd wijzigen in de instellingen, onder **Venster en taal**. Verder maakt Caruspex alleen verbinding met internet als je een probleemrapport of het bestand van een volledige controle verstuurt (zie hieronder). Het contact met een wifi-adapter, een ENET-kabel of een DoIP-auto blijft in je lokale netwerk.

Vanaf versie 0.42 is er nog één verzoek, en alleen als je in de boordcomputer een land voor de brandstofprijs kiest. Caruspex laadt dan hooguit één keer per dag een klein bestand met de gemiddelde prijzen van alle landen van zijn website, die bij GitHub draait. Het gekozen land wordt niet meegestuurd. GitHub ziet je IP-adres en de versie van Caruspex.

Alleen de op GitHub gepubliceerde releases zoeken naar updates; een kopie die je zelf bouwt doet dat nooit. Zoekt Caruspex naar een update of downloadt het er een, dan ziet GitHub, zoals bij elke download, het IP-adres van de computer en de versie van Caruspex; Caruspex zelf verstuurt en bewaart verder niets, en niemand anders, het project inbegrepen, ziet het. Daarvoor geldt de privacyverklaring van GitHub. Updates komen alleen uit de releases van de Caruspex-repository. Knoppen als **Melden op GitHub** openen alleen je browser; wat je daar plaatst, bepaal je zelf. Geïnstalleerd vanuit F-Droid vraagt Caruspex niets en zoekt het nooit naar updates: die brengt F-Droid.

## iPhone en iPad

Caruspex vraagt om Bluetooth om een Bluetooth LE-adapter te bereiken en om het lokale netwerk om een wifi-adapter te bereiken. Het vraagt nooit om je locatie. Vanaf versie 0.42 vraagt de versie uit TestFlight één keer of ze bij GitHub naar nieuwe versies mag zoeken, zoals hierboven beschreven. Verder maakt de app alleen verbinding met internet als je een probleemrapport of het bestand van een volledige controle verstuurt; nieuwe versies komen via Apple. Installeer je een testversie via TestFlight, dan geeft Apple crashrapporten, gebruikscijfers en de feedback die je stuurt door aan het project. Daarvoor geldt het privacybeleid van Apple.

## Android

Tot en met Android 11 laat het systeem een app Bluetooth LE-adapters alleen vinden met de locatietoestemming. Caruspex vraagt daar alleen om die reden om en leest je locatie nooit. Vanaf Android 12 vraagt het in plaats daarvan de Bluetooth-toestemming, gemarkeerd als nooit gebruikt voor locatie. Weigert een adapter met klassieke Bluetooth de verbinding, dan kijkt Caruspex of de app Torque is geïnstalleerd, omdat die de adapter bezet kan houden. Dat dient alleen voor een aanwijzing op het scherm.

## Probleemrapporten alleen op verzoek

Als iets niet lukt of Caruspex crasht, maakt **Probleem melden** een rapport op je computer: versie, systeem, taal, de open pagina, de fout, het soort adapter en of die verbonden is, hoeveel regeleenheden en codes er zijn gevonden, het protocol, merk, model en bouwjaar van de auto en de laatste vragen aan de auto met de antwoorden. Er staat ook in welke pagina's je hebt geopend, op welke knoppen je hebt gedrukt en wat het programma aan het doen was, met tijden, maar nooit wat je hebt getypt. Eruit geknipt worden de laatste zeven tekens van het VIN, serienummers, het nummer van de startonderbreker, adressen, de naam van de adapter, je notities uit de garage en je thuismap. **Wat wordt er verstuurd?** toont precies die tekst. Je kunt hem kopiëren, opslaan of op GitHub melden, waar hij openbaar is. Op Android, de iPhone en de Mac staat er ook in of Caruspex Bluetooth mag gebruiken. Van een apparaat met Bluetooth LE staan ook de technische nummers van zijn diensten erin, zonder naam en adres. Je kunt het ook per e-mail sturen; het project ziet dan je mailadres. Op GitHub staat de naam van je account erbij.

**Hele auto controleren** leest alles één keer en schrijft elke vraag aan adapter en auto op met antwoord en tijd, ook als het log uit staat. Daarvan maakt Caruspex één bestand: dit log en een rapport zoals hierboven, met de foutcodes. Dezelfde gegevens worden eruit gehaald. Het venster toont wat erin staat, en het gaat nergens heen tenzij je op **Bestand versturen** drukt of het opslaat en zelf doorgeeft. Het niet opgeschoonde log wordt gewist zodra het bestand klaar is, en het bestand als je het venster sluit. Op je apparaat blijft alleen wat je hebt opgeslagen.

**Anoniem versturen** en **Bestand versturen** sturen het rapport of het bestand naar de server van het project, en alleen als je erop drukt. De server wordt beheerd door de ontwikkelaar van Caruspex (SenseiIssei, dev@senseiissei.dev) en staat bij IONOS SE in Duitsland. Rapporten en bestanden blijven daar hoogstens 30 dagen en worden dan gewist. Om een fout op te lossen kan een kopie op de computer van het project komen; ook die wordt uiterlijk na 180 dagen gewist. De overdracht is versleuteld. Daarbij ziet de server je IP-adres, houdt het een paar minuten in het geheugen als bescherming tegen een stortvloed aan verzoeken en schrijft het nergens op. Lukt het versturen op dat moment niet, dan wacht een rapport hoogstens 30 dagen op je apparaat en gaat het weg zodra het weer kan; tot dan kun je het wissen in de instellingen, onder **Mijn meldingen**. Een bestand wacht niet. Je e-mailadres staat alleen in het rapport als je het zelf invult omdat je antwoord wilt; het rapport is dan niet meer anoniem.

Na een reparatie vraagt Caruspex wat het was. Het antwoord blijft op je apparaat. Druk je op **Delen**, dan toont het venster de tekst voordat er iets uitgaat: de foutcode, het soort auto, het onderdeel en de zin die je schreef. Je kunt hem anoniem naar de hierboven genoemde server versturen, of GitHub in je browser of een e-mail openen; er wordt niets vanzelf verstuurd.

## Verantwoordelijke en je rechten

Verantwoordelijk voor de gegevens die bij het project aankomen is:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex is een hobbyproject van een privépersoon, geen bedrijf.

**Rechtsgrond:** Rapporten en bestanden verwerk ik met je toestemming (art. 6 lid 1 onder a AVG), die je geeft door op de knop te drukken. Dat de server het IP-adres kort in het geheugen houdt, berust op het gerechtvaardigde belang om hem te beschermen tegen een stortvloed aan verzoeken (art. 6 lid 1 onder f AVG). Je hoeft niets te versturen; Caruspex werkt ook zonder.

**Je rechten:** Je kunt inzage in je gegevens vragen, ze laten corrigeren, wissen of de verwerking laten beperken, ze in een gangbaar formaat krijgen en bezwaar maken tegen de verwerking. Je toestemming kun je op elk moment voor de toekomst intrekken. Schrijf daarvoor naar het adres hierboven en noem het nummer van je rapport. Zonder het nummer is een anoniem rapport aan niemand te koppelen.

**Klacht:** Je kunt een klacht indienen bij een toezichthouder voor gegevensbescherming, bijvoorbeeld die van je woonplaats.

## AI-programma's (MCP-server)

Vanaf versie 0.33 kan het opdrachtregelprogramma `caruspex_cli` als MCP-server dienen voor AI-programma's zoals Claude Desktop. Die draait alleen als je hem daar zelf invult. Caruspex stuurt ook dan niets naar het internet, maar geeft zijn antwoorden aan het AI-programma, en de meeste van die programma's geven ze door aan de aanbieder van de AI.

In die antwoorden staan foutcodes, live waarden, merk, model en bouwjaar van de auto, onderdeelnummers en een ingekort VIN. Het volledige VIN en serienummers staan er alleen in als je de server met `--full-ids` start. De garage wordt nooit gelezen. Wat de aanbieder van de AI met de antwoorden doet, staat in zijn eigen privacyverklaring.

De app kan haar verbinding aan deze server uitlenen, maar alleen als je in de instellingen **AI leest mee** inschakelt, en alleen tot je Caruspex sluit. Dezelfde antwoorden gaan dan naar de AI, altijd met een ingekort VIN, ook met `--full-ids`. Een teken in de titelbalk laat zien dat het aan staat en wat er wordt gelezen. De laatste 20 opvragingen staan alleen in het werkgeheugen.

## Opnames delen zonder persoonlijke gegevens

Opnames van echte auto's helpen om Caruspex beter te maken voor meer auto's. **Opname delen** maakt een kopie en laat je precies zien wat blijft en wat verdwijnt:

- **Verwijderd**: de laatste cijfers van het VIN (overal in het bestand), de poortnaam en het Bluetooth- of netwerkadres van de adapter, het tijdstip, serienummers en werkplaatscodes, de nummers van de startonderbreker en de adapter.
- **Nooit in een opname**: je locatie en gebruikersgegevens.
- **Blijft**: de aanvragen en antwoorden, het adaptertype, het protocol en de datum. Bewaart een fabrikant een serienummer op een eigen plek, dan kan het nog in een antwoord staan.

Het bestand blijft op je computer tot je het opslaat en zelf aan een GitHub-issue toevoegt. Er wordt niets automatisch geüpload.

## Het testprogramma

Het [formulier voor testrapporten](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) vraagt naar de auto, het bouwjaar, de motor en de adapter. Het vraagt alleen om een ingekort VIN; plaats nooit het volledige VIN, je kenteken of je naam.

## Caruspex Web

Caruspex Web draait volledig in de browser. De pagina laadt alleen haar eigen bestanden van GitHub Pages; zoals bij elke website ziet GitHub daarbij het IP-adres. De adapter praat alleen met het open tabblad, de foutcodes worden nergens heen gestuurd en na het bezoek wordt niets bewaard: geen account, geen cookies, geen tellingen. Het beveiligingsbeleid van de pagina blokkeert verbindingen met elk ander adres. Foutcodes worden pas gewist nadat je dat bevestigt.
