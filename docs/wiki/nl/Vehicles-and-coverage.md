<!-- en: 13f59ccb -->
# Voertuigen en dekking

## Het korte antwoord

- **Motorgegevens en fouten** werken bij elke auto met OBD-II of EOBD: in de VS vanaf 1996, in Europa benzine vanaf 2001 en
  diesel vanaf 2004.
- **Alle regeleenheden** hangt af van merk en bouwjaar, zie [Regeleenheden](Control-units.md#which-way-reaches-what).
- **Oudere auto's** van de VW-groep vanaf ongeveer 1990 werken met een KKL-kabel.
- **Motorfietsen** vanaf Euro 5 werken met een adapterkabel voor hun stekker, **vrachtwagens en bussen** via SAE J1939.
- Auto's zonder diagnoseaansluiting staan ook in de catalogus, en Caruspex zegt dat er niets aan te sluiten is.

De pagina **Voertuigen** in de expertmodus vertelt per model welke aansluiting het heeft, waar die zit en welke weg werkt. Ze
controleert ook een VIN.

<img src="../screenshot-vehicles.png" alt="Voertuigcatalogus" width="800">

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

[docs/coverage.md](../coverage.md) is een Duitstalige lijst voor beheerders die `tools/coverage.py` zelf schrijft. Ze laat zien
voor welk deel van de generaties er iets is: model uit het VIN, afmetingen, motorcodes, fabrikantwaarden, regeleenheden,
fabrikantcodes en aansluiting. De *gewogen* kolommen tellen elke generatie zo vaak als ze op de weg voorkomt, dus een veel
voorkomende auto weegt zwaarder dan een zeldzame. Daaronder staat een lijst met hiaten, de nuttigste eerst.

## Ontbreekt er iets of klopt er iets niet?

Laat het me weten met een [melding](Reporting-a-problem.md), of voeg het zelf toe:
[Gegevens en adapters toevoegen](Adding-data-and-adapters.md).
