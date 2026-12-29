<!-- en: 92619711 -->
# AI-programma's

Een AI-programma op je computer kan de auto via Caruspex uitlezen. Je vraagt het in je eigen woorden, bijvoorbeeld "Wat is er
mis met mijn auto?", de AI kiest de vraag en Caruspex doet het uitlezen. Dit werkt met elk programma dat het *Model Context
Protocol* (MCP) spreekt.

**Tot nu toe is dit alleen getest met de demo-auto, met opnames en met gesimuleerde adapters, niet op een echte auto.**

## Voor je begint

- **De antwoorden gaan naar de AI die jij gekozen hebt**, bij de meeste programma's naar de servers van de maker. Daarom wordt
  het VIN ingekort en worden serienummers weggelaten. De garage wordt nooit gelezen.
- **Alleen met geparkeerde auto**, nooit tijdens het rijden.
- **Een AI kan het mis hebben.** Caruspex zegt wat er gemeten is. Wat de AI ervan maakt, komt voor haar eigen rekening. Een foutcode noemt een
  stroomkring, niet het onderdeel dat je moet kopen.

## Instellen

1. Je hebt het [opdrachtregelprogramma](Command-line.md) `caruspex_cli` nodig. De Windows-installer levert het mee.
2. Voer het in je AI-programma in als lokale server: het volledige pad van `caruspex_cli` als commando en `mcp` als argument.
   De precieze invoer voor elk programma staat in [docs/mcp.md](../mcp.md#setting-it-up).
3. Probeer het zonder auto: vraag de AI om verbinding te maken met de demo-auto.

Het AI-programma start Caruspex zelf en sluit het ook weer af. Er wordt geen netwerkpoort geopend.

## Wat de AI kan doen

| Wat de AI kan | Auto nodig |
|---|---|
| een foutcode uitleggen, een model en zijn diagnosestekker vinden, de adapters opsommen | nee |
| storingen, live waarden, readiness, de regeleenheden en de gezondheidscheck lezen | ja |
| storingen van motor en versnellingsbak wissen, alleen als je dat bij de start hebt toegestaan | ja |

Er is geen codering, geen actuatortest en geen met de hand getypt commando. Die hulpmiddelen bestaan daar niet.

## Laten meelezen met de app

Als Caruspex open en verbonden is, kan de AI deze verbinding gebruiken, ook bij Bluetooth LE-adapters, die hij zelf niet kan
openen. Zet het aan in de [instellingen](Settings.md) onder **AI leest mee**. Het stopt wanneer je Caruspex sluit.

- De AI kan daar alleen lezen. Wissen is op deze manier niet mogelijk.
- Wat jij aanklikt, gaat voor. Je kunt Caruspex minimaliseren of in een ander venster werken, de AI leest gewoon verder.
- Bij een auto zonder VIN geldt het model dat je in Caruspex hebt gekozen ook voor de AI.
- De titelbalk laat zien dat het aanstaat en wat er gelezen wordt. **Wat de AI heeft gelezen** toont de laatste verzoeken.

## Storingen laten wissen

Zonder het argument `--allow-clear` en een map kan de AI niets wissen. Met dat argument slaat Caruspex eerst de codes in deze map
op. Daarna toont je AI-programma een vraag van Caruspex met de codes erin. Alleen jouw ja daar telt, en maar één keer. Lees
eerst [wat wissen doet](Faults-and-what-to-do.md#clearing-faults).

## Goed om te weten

- Een adapter bedient één programma tegelijk. Verbreek eerst de verbinding in de app, of laat de AI meelezen.
- Een wifi-adapter op een ander adres dan `192.168.0.10:35000` moet worden toegestaan met `--wifi`.
- **Toyota 4Runner van 2003 en 2004:** voeg `--no-can` toe, zie
  [Protocollen](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Alle argumenten en hulp bij problemen staan in [docs/mcp.md](../mcp.md).
