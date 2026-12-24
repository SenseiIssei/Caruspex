<!-- en: ad612b92 -->
# Garage en back-up

Elke auto die Caruspex gezien heeft, krijgt een plek in de **Garage**, herkend aan zijn VIN. Alles blijft op je apparaat.

## Wat een auto heeft

| Tabblad | Wat erin staat |
|---|---|
| Verloop | elke controle met score, fouten en kilometerstand; een waarschuwing als de kilometerstand is gedaald |
| Onderhoud | wat wanneer aan de beurt is, op afstand of tijd |
| Ritten | de ritten van de boordcomputer |
| Tankboek | tankbeurten; twee volle geven het echte verbruik |
| Scans | de laatste scans van alle regeleenheden en wat er daartussen veranderd is |
| Componenttests | hoe dicht de eigen tests van de auto in de loop van de tijd bij hun grenzen komen |
| Opmerking | alles wat je wilt onthouden |

Oudere auto's zonder VIN in de regeleenheid kunnen niet opnieuw herkend worden.

## Back-up

1. **Back-up van garage maken** slaat alles op in één JSON-bestand.
2. **Back-up laden** voegt de auto's uit zo'n bestand toe. Het verwijdert niets.

Zo neem je je garage ook mee naar een andere computer. Het bestand bevat volledige VIN's en je notities, dus zet het niet
openbaar online.

**Verwijderen** wist één auto met zijn geschiedenis. Dat kan niet ongedaan worden gemaakt.

## Waar de bestanden staan

**Opslaglocatie openen** in de instellingen opent de map. De garage is één bestand, `garage.json`. Kan het niet geopend
worden, bijvoorbeeld omdat een back-upprogramma het vasthoudt, dan zegt Caruspex dat en probeert het opnieuw. Is het
beschadigd, dan wordt het oude bestand bewaard.
