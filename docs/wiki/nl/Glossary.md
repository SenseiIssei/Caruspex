<!-- en: f85ff12c -->
# Woordenlijst

De app heeft ook een woordenlijst, onder **Kennis**.

## Fouten

| Woord | Betekenis |
|---|---|
| DTC | *Diagnostic trouble code*: een foutcode zoals P0301. De eerste letter is het gebied: P aandrijving, C onderstel, B carrosserie, U netwerk. |
| Pending fault | Fout in afwachting: één keer gezien en nog niet bevestigd. Het lampje is nog uit. |
| Permanent fault | Permanente fout: kan niet met de hand gewist worden. De auto verwijdert hem als zijn eigen test weer geslaagd is. |
| MIL | *Malfunction indicator lamp*: het motorlampje. |
| Freeze frame | De waarden op het moment dat een fout optrad. |
| Readiness monitors | Gereedheidsmonitoren: zelftests van de emissieonderdelen. Na het wissen beginnen ze opnieuw en moet er wat gereden worden. |
| Drive cycle | Rijcyclus: een rit waarin de auto zijn zelftests kan afronden. |
| Mode 06 | De resultaten van de eigen componenttests van de auto, met grenswaarden. |
| Misfire | Overslag: het mengsel in een cilinder is niet verbrand. Een knipperend motorlampje waarschuwt ervoor, omdat het de katalysator kan vernielen. |

## Waarden

| Woord | Betekenis |
|---|---|
| PID | *Parameter ID*: het nummer van een live-waarde, bijvoorbeeld 0C voor het toerental. |
| STFT, LTFT | *Fuel trim* (brandstofcorrectie) op korte en lange termijn: hoeveel de motor het mengsel bijstelt, in procenten. |
| Lambda | De verhouding tussen lucht en brandstof. 1 is ideaal voor een benzinemotor. |
| SOC | *State of charge*: de laadtoestand van een accu. |
| SOH | *State of health*: wat er over is van de oorspronkelijke capaciteit van de accu, zoals de auto die schat. |

## Auto en netwerk

| Woord | Betekenis |
|---|---|
| ECU | *Electronic control unit* (elektronische regeleenheid): een van de vele kleine computers in een auto. |
| VIN | *Vehicle identification number* (chassisnummer), 17 tekens. |
| OBD-II, EOBD | De diagnosestandaard waaraan elke nieuwere auto moet voldoen, en de Europese versie ervan. |
| CAN | Het netwerk dat de regeleenheden verbindt. |
| CAN FD | Een snellere CAN met langere berichten. |
| K-line | K-lijn: een trage enkele draad voor diagnose in oudere auto's. |
| Gateway | De regeleenheid tussen de diagnoseaansluiting en de andere netwerken. |
| UDS | *Unified Diagnostic Services*: de taal van moderne regeleenheden. |
| KWP1281, KWP2000 | Oudere diagnosetalen, vooral van de VW-groep. |
| J1939 | De netwerkstandaard van vrachtwagens en bussen. |
| DoIP | Diagnose via een netwerkkabel. |

## Adapters

| Woord | Betekenis |
|---|---|
| ELM327 | De chip, of een van de vele kopieën ervan, in de meeste goedkope adapters. |
| STN | De chip in OBDLink-adapters, die meer begrijpt dan een ELM327. |
| KKL cable | KKL-kabel: een USB-kabel met een directe lijn naar de K-lijn, ook VAG 409.1 genoemd. |
| ENET cable | ENET-kabel: een netwerkkabel voor BMW en Mini. |
| J2534, PassThru | Een standaard voor de stuurprogramma's van professionele interfaces op Windows. |
| Bluetooth LE | *Low Energy*: de nieuwere Bluetooth zonder koppelen, en de enige die een iPhone voor elke app openstelt. |

## Werkplaats

| Woord | Betekenis |
|---|---|
| Basic setting | Basisinstelling: de regeleenheid leert de eindaanslagen van een onderdeel, bijvoorbeeld van de gasklep. |
| Adaptation | Adaptatie: een opgeslagen correctiewaarde in een regeleenheid. Deze versie van Caruspex leest die alleen. |
| Output test | Uitgangstest: de regeleenheid beweegt haar onderdelen een voor een, zodat je ze kunt horen of zien. |
| Coding, flashing | Coderen, flashen: de configuratie of het programma van een regeleenheid veranderen. Coderen kan deze versie niet, en flashen doet Caruspex nooit. |
