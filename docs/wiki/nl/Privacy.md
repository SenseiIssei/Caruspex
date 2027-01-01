<!-- en: 1b4bbed6 -->
# Privacy

Caruspex werkt op je eigen apparaat. Er is geen account, geen cloud en geen tracking.

## Wat op je apparaat wordt opgeslagen

| Wat | Wanneer |
|---|---|
| Instellingen | altijd |
| Garage: VIN, controles, kilometerstand, scans, ritten, je notities | na het verbinden van een auto |
| Kalibratiegegevens: uitlezingen van de sensoren die je hebt gekozen, zonder datum, plaats en VIN | alleen als je het voor een auto aanzet |
| Opnames, CSV-bestanden, rapporten | alleen als je ze opslaat |
| Logbestand | alleen als je het aanzet |
| Crash- en probleemrapporten | alleen na een crash of als je er een maakt |

**Opslaglocatie openen** in de instellingen toont de map, **Alle gegevens verwijderen** maakt hem leeg.

## Wat via internet gaat

- **De updatecontrole**, alleen nadat je ja hebt gezegd. Die vraagt GitHub naar de nieuwste versie. Zoals bij elke website ziet
  GitHub je IP-adres. Er wordt niets over jou of de auto verstuurd.
- Vanaf versie 0.42 is er nog één verzoek, en alleen als je in de boordcomputer een land voor de brandstofprijs kiest. Caruspex laadt dan hooguit één keer per dag een klein bestand met de gemiddelde prijzen van alle landen van zijn website, die bij GitHub draait. Het gekozen land wordt niet meegestuurd. GitHub ziet je IP-adres en de versie van Caruspex.
- **Een probleemrapport of het bestand van een volledige controle**, alleen als je op **Anoniem versturen** of **Bestand versturen** drukt. Het gaat naar mijn server in Duitsland en wordt daar uiterlijk na 30 dagen gewist, een kopie om de fout op te lossen uiterlijk na 180 dagen. De server ziet je IP-adres en slaat het niet op.
- **Verder niets uit zichzelf.** Knoppen zoals *Melden op GitHub* openen alleen je browser.
- **Wat was het uiteindelijk?** blijft op je apparaat. Druk je op **Delen**, dan zie je eerst de tekst. Daarna stuur je hem anoniem naar mijn server, of open je GitHub of je mailprogramma; die twee manieren zijn niet anoniem. Er staat geen VIN in.
- **[AI-programma's](AI-programs.md)**, alleen als je er een instelt: Caruspex geeft zijn antwoorden aan dat programma, en de
  meeste programma's sturen ze door naar de maker van de AI. Het VIN daarin is ingekort.
- Adapters met wifi en netwerkkabels blijven in je lokale netwerk.
- Vanaf versie 0.42 vraagt ook de iPhone-versie uit TestFlight het voordat ze naar updates zoekt. Voor TestFlight gelden de regels van Apple.

## Voordat je iets doorgeeft

| Bestand | Bevat |
|---|---|
| Testverslag | geen VIN en geen kenteken |
| Probleemrapport | het VIN zonder de laatste zeven tekens, geen serienummers, geen adressen, wel de gebruikte pagina's en knoppen |
| Gedeelde opname | het VIN zonder de laatste cijfers, geen tijdstip |
| Diagnoserapport, back-up van de garage, logbestand | **het volledige VIN** |

De volledige privacypagina staat op de [website](https://senseiissei.github.io/Caruspex/en/privacy.html).
