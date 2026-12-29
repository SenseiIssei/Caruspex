<!-- en: 3c0b36cc -->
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
