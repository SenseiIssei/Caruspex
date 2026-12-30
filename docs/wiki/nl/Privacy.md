<!-- en: 6e005ab5 -->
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
- **Verder niets uit zichzelf.** Knoppen zoals *Melden op GitHub* openen alleen je browser.
- **Wat was het uiteindelijk?** blijft op je apparaat. Druk je op **Delen**, dan zie je eerst de tekst, daarna opent GitHub of
  je mailprogramma. Er staat geen VIN in, maar het is niet anoniem.
- **[AI-programma's](AI-programs.md)**, alleen als je er een instelt: Caruspex geeft zijn antwoorden aan dat programma, en de
  meeste programma's sturen ze door naar de maker van de AI. Het VIN daarin is ingekort.
- Adapters met wifi en netwerkkabels blijven in je lokale netwerk.
- De iPhone-versie zoekt niet naar updates. Bij een testversie uit TestFlight gelden de regels van Apple.

## Voordat je iets doorgeeft

| Bestand | Bevat |
|---|---|
| Testverslag | geen VIN en geen kenteken |
| Probleemrapport | het VIN zonder de laatste zeven tekens, geen serienummers, geen adressen, wel de gebruikte pagina's en knoppen |
| Gedeelde opname | het VIN zonder de laatste cijfers, geen tijdstip |
| Diagnoserapport, back-up van de garage, logbestand | **het volledige VIN** |

De volledige privacypagina staat op de [website](https://senseiissei.github.io/Caruspex/en/privacy.html).
