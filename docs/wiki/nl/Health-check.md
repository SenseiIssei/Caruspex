<!-- en: e7c0706c -->
# Gezondheidscheck

Eén knop, een korte meting en een score van 0 tot 100. Elk verloren punt wordt uitgelegd.

<img src="../screenshot-health.png" alt="Resultaat van een gezondheidscheck" width="800">

## Zo doe je het

1. Verbind en start de motor. Een warme motor geeft het beste resultaat.
2. Open **Gezondheidscheck**, kies 15, 30 of 90 seconden en start.
3. Lees de bevindingen van boven naar beneden: de ergste staan bovenaan.

## Wat gecontroleerd wordt

Foutcodes en motorlampje, gereedheid, brandstofmengsel, lambdasondes, overslag, koeling en andere temperaturen, de
12V-voeding, de eigen componenttests van de auto (modus 06), en hoe ver de auto gereden heeft sinds het geheugen gewist is of
met het lampje aan. Vrachtwagens hebben eigen controles.

Wat de auto niet beantwoord heeft, wordt apart vermeld. Het resultaat beweert nooit meer te weten dan de auto gezegd heeft.

## Hoe de score tot stand komt

Ze begint op 100. Elke melding kost 3 punten, elke waarschuwing 12, elke ernstige bevinding 30. Met een waarschuwing is de
score nooit hoger dan 84, met een ernstige bevinding nooit hoger dan 49, zodat één groot probleem niet kan schuilgaan achter
veel goede resultaten. Beantwoordt de auto geen enkele controle, dan is er geen score.

## De afzonderlijke controles

Twee pagina's in de expertmodus tonen de details:

- **Controles en uitstoot**: de gereedheidsmonitoren sinds het wissen en tijdens deze rit, hoe je de openstaande afrondt, en
  het freeze frame. Bij de apk moeten de monitoren compleet zijn.
- **Componentbewaking**: de resultaten van de eigen tests van de auto met de gemeten waarde en de grenzen, niet alleen
  geslaagd of niet. Ze worden in de [garage](Garage-and-backup.md) bewaard, en vanaf het derde resultaat laat Caruspex zien of
  een waarde op haar grens afgaat.

**Controles en uitstoot** heeft ook een veld voor zelf getypte adaptercommando's zoals `ATI` of `0100`. Alleen wat leest of de
adapter instelt, is toegestaan.
