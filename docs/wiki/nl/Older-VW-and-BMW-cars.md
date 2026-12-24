<!-- en: 9d8f9f58 -->
# Oudere VW's en BMW's

Deze pagina's zijn voor auto's die ouder zijn dan diagnose via CAN. Ze zitten in de expertmodus onder **Oudere auto's
(K-Line)** en gebruiken een kabel met een seriële chip in plaats van een ELM327. Ze werken op een computer, niet op een
telefoon.

## VW, Audi, Seat en Skoda met een KKL-kabel

Een KKL-kabel (VAG 409.1) bereikt elke regeleenheid van auto's van ongeveer 1990 tot 2004. Caruspex spreekt KWP1281 en KWP2000
en zoekt zelf uit welke de eenheid gebruikt.

| Pagina | Wat die doet |
|---|---|
| Eerste test aan de auto | controleert kabel en auto stap voor stap, leest alleen, de beste plek om te beginnen |
| Regeleenheden via KKL | scan, fouten, meetwaardeblokken |
| Gasklephuis | basisinstelling van de gasklep |
| Adaptatie en uitgangstests | leest adaptatiekanalen, voert de uitgangstest uit |

### De kabel instellen

1. Neem als het kan een kabel met een echte FTDI-chip. De goedkoopste klonen raken bytes kwijt.
2. Zet op Windows de **latentietimer** van de poort op 1 ms: Apparaatbeheer, Poorten, je kabel, Poortinstellingen,
   Geavanceerd.
3. Steek hem rechtstreeks in de computer, zonder USB-hub, en sluit andere diagnoseprogramma's.
4. Test hem zonder auto: `caruspex_cli kklcheck --port COM3`

### Wat beperkt is, en waarom

- **Basisinstelling** van de gasklep: alleen via KWP1281, alleen voor de motor, alleen blokken 060 en 098. Via KWP2000 en
  TP 2.0 is ze geblokkeerd, omdat er geen veilige manier gedocumenteerd is. Gebruik haar in versies vóór 0.32 alsjeblieft niet
  via die protocollen.
- **Uitgangstest**: alleen voor de motor (01), airconditioning (08) en centrale elektronica (09). Hij beweegt echte
  onderdelen, dus hij blijft geblokkeerd voor airbag, remmen, stuurinrichting en al het andere.
- **Adaptatiekanalen** zijn alleen-lezen. Een verkeerde waarde in het verkeerde kanaal kan een auto onbruikbaar maken.

Alles wat een onderdeel beweegt, vraagt eerst. Parkeer de auto, motor uit, handen uit de motorruimte.

## BMW E-serie via de K-lijn

Met een **K+DCAN-kabel** in de K-lijnstand bevraagt de pagina **BMW via K-Line** de regeleenheden van de E36 tot E90 tot
ongeveer maart 2007 via DS2, KWP2000 en BMW-FAST. Een scan duurt ongeveer een halve minuut.

- Getoond worden de eenheden met hun identificatie en fouten. BMW publiceert geen teksten bij deze codes, dus de meeste zijn
  kale nummers.
- Wissen kan na een vraag. Coderen, adaptatie en uitgangstests bestaan hier niet.
- De D-CAN-stand van de kabel wordt niet ondersteund.

> Dit onderdeel is tot nu toe alleen tegen gesimuleerde auto's getest, niet op een echte BMW. Een
> [melding](Reporting-a-problem.md) helpt.

Voor BMW en Mini vanaf de F-serie gebruik je een ENET-kabel of een ELM327, zie [Regeleenheden](Control-units.md).

Meer over de kabels: [KKL](https://senseiissei.github.io/Caruspex/en/kkl.html),
[K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html), [ENET](https://senseiissei.github.io/Caruspex/en/enet.html).
