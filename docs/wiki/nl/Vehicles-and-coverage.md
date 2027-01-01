<!-- en: 5168727b -->
# Voertuigen en dekking

## Het korte antwoord

- **Motorgegevens en fouten** werken bij elke auto met OBD-II of EOBD: in de VS vanaf 1996, in Europa benzine vanaf 2001 en
  diesel vanaf 2004. Zie voor andere landen [Japan, China en Korea](#japan-china-and-korea).
- **Alle regeleenheden** hangt af van merk en bouwjaar, zie [Regeleenheden](Control-units.md#which-way-reaches-what).
- **Oudere auto's** van de VW-groep vanaf ongeveer 1990 werken met een KKL-kabel.
- **Motorfietsen** vanaf Euro 5 werken met een adapterkabel voor hun stekker, **vrachtwagens en bussen** via SAE J1939.
- Auto's zonder diagnoseaansluiting staan ook in de catalogus, en Caruspex zegt dat er niets aan te sluiten is.

De pagina **Voertuigen** in de expertmodus vertelt per model welke aansluiting het heeft, waar die zit en welke weg werkt. Ze
controleert ook een VIN.

<img src="../screenshot-vehicles.png" alt="Voertuigcatalogus" width="800">

## Japan, China en Korea

| Gebouwd voor | Standaarddiagnose voor motorgegevens en fouten |
|---|---|
| Japan | Nieuwe modellen sinds oktober 2008, oudere modellen die nog in productie zijn en importauto's sinds september 2010. Het heet daar J-OBD II en gebruikt dezelfde aansluiting en dezelfde protocollen. |
| China | Verplicht sinds 2008, voor alle benzineauto's die sinds medio 2009 zijn verkocht. |
| Korea | Benzineauto's stapsgewijs vanaf 2005 en allemaal vanaf 2007, zoals het milieuministerie het in 2004 had gepland. |

- **Oudere auto's** kunnen dezelfde aansluiting hebben en toch niet antwoorden. Proberen kost niets: uitlezen verandert niets aan de auto.
- **Auto's die voor Japan zijn gebouwd** hebben een framenummer zoals `NHP10-1234567` in plaats van een VIN van 17 tekens. De VIN-controle op de
  pagina **Voertuigen** kent er veel van en noemt merk en model. Het modeljaar zit niet in het nummer.
- **Elektrische auto's** hoeven geen standaardwaarden te geven. Wat er bij hen wel werkt, staat op
  [Accu en elektrische auto's](Battery-and-electric-cars.md).
- **De officiële keuring** gebruikt eigen apparaten, in Japan sinds oktober 2024 ook via deze aansluiting. Caruspex vervangt die niet.
  De [gezondheidscheck](Health-check.md) laat vooraf zien of er fouten zijn opgeslagen. Haal je adapter eruit vóór de keuring.
- Tot nu toe heeft niemand een test gemeld met een auto die voor een van deze landen is gebouwd. Jouw
  [testrapport](Tested-cars.md#add-your-car) zou het eerste zijn.

## In cijfers

| Wat | Hoeveel |
|---|---:|
| Merken | {{brands}} |
| Modelgeneraties | {{generations}} |
| Generaties met de exacte plek van de aansluiting | {{sockets}} |
| Regeleenheden die bij naam bekend zijn | {{units}} |
| Merkfamilies van deze regeleenheden | {{unit-families}} |

De getallen zijn geteld uit de huidige broncode, dus ze kunnen iets vooruitlopen op de nieuwste release.

## In de catalogus staan is niet hetzelfde als getest zijn

| Niveau | Wat het betekent |
|---|---|
| In de catalogus | Caruspex kent het model, zijn aansluiting en zijn protocol. |
| Gegevens beschikbaar | Er zijn adressen van regeleenheden, fabrikantcodes of fabrikantwaarden voor, uit vrije bronnen. |
| Getest | Iemand heeft Caruspex op deze auto geprobeerd en dat gemeld, zie [Geteste auto's](Tested-cars.md). |

Veel van de gegevens komt uit de Verenigde Staten. Een fabrikant kan een code bij een auto voor een andere markt anders
gebruiken.

## De dekkingslijst lezen

[docs/coverage.md](../coverage.md) is een Engelstalige lijst voor beheerders die `tools/coverage.py` zelf schrijft. Ze laat zien
voor welk deel van de generaties er iets is: model uit het VIN, afmetingen, motorcodes, fabrikantwaarden, regeleenheden,
fabrikantcodes en aansluiting. De *gewogen* kolommen tellen elke generatie zo vaak als ze op de weg voorkomt, dus een veel
voorkomende auto weegt zwaarder dan een zeldzame. Daaronder staat een lijst met hiaten, de nuttigste eerst.

## Ontbreekt er iets of klopt er iets niet?

Laat het me weten met een [melding](Reporting-a-problem.md), of voeg het zelf toe:
[Gegevens en adapters toevoegen](Adding-data-and-adapters.md).
