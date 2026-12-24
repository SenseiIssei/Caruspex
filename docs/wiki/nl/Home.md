<!-- en: 842b7778 -->
# Caruspex

**Caruspex leest wat je auto heeft opgeslagen en legt het uit in gewone taal.** Het is een gratis diagnoseprogramma voor
auto's, motorfietsen en vrachtwagens: steek een adapter in de diagnoseaansluiting, verbind, en zie de fouten, wat ze betekenen, hoe
dringend ze zijn en wat je nu moet doen. Het draait op Windows, Linux, macOS en Android, spreekt 18 talen en werkt zonder
account, zonder reclame en zonder internet. Een iPhone-app is in test.

Deze wiki beschrijft versie **{{version}}**.

<img src="../screenshot-overview.png" alt="Startpagina van Caruspex met de demo-auto" width="800">

## Voor wie het is

- **Auto-eigenaren** die willen weten wat een waarschuwingslampje betekent voordat ze naar de garage rijden.
- **Mensen die een occasion kopen** en achter een pas gewist foutgeheugen willen kijken.
- **Hobbymonteurs** die live-waarden, elke regeleenheid en de meetwaardeblokken van oudere auto's van de Volkswagen-groep
  nodig hebben.
- **Ontwikkelaars** die een open diagnosekern in Rust, een opdrachtregelprogramma of vrije gegevens over auto's willen.

## Waar te beginnen

| Ik wil ... | Pagina |
|---|---|
| het installeren | [Installatie](Installation.md) |
| weten welke adapter ik moet kopen | [Een adapter kiezen](Choosing-an-adapter.md) |
| voor het eerst met mijn auto verbinden | [Eerste verbinding](First-connection.md) |
| rondkijken zonder auto | [Demo-auto](Demo-car.md) |
| een foutcode begrijpen | [Fouten en wat te doen](Faults-and-what-to-do.md) |
| weten of mijn auto ondersteund wordt | [Voertuigen en dekking](Vehicles-and-coverage.md) |
| een verbinding repareren die niet werkt | [Problemen oplossen](Troubleshooting.md) |
| het in een script gebruiken | [Opdrachtregel](Command-line.md) |
| het bouwen of aanpassen | [Bouwen en testen](Building-and-testing.md) |

## Alles in deze wiki

{{map}}

## Lees dit eerst

- **Tot nu toe zijn maar een paar echte auto's geprobeerd.** Het grootste deel van Caruspex is getest tegen gesimuleerde
  regeleenheden. De eerlijke lijst staat bij [Geteste auto's](Tested-cars.md), en een melding van jouw auto helpt enorm.
- **Caruspex leest vooral.** Wat het in een auto kan veranderen, en wat het nooit doet, staat bij
  [Veiligheid en grenzen](Safety-and-limits.md).
- **Bedien het nooit tijdens het rijden.** Stel het in terwijl de auto geparkeerd staat.

## Andere plekken

- [De nieuwste release downloaden](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Documentatiewebsite](https://senseiissei.github.io/Caruspex/en/index.html) in 18 talen
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), een prototype voor Chrome en Edge dat niet geïnstalleerd hoeft te worden
- [Foutcodedatabank](https://senseiissei.github.io/Caruspex/en/dtc/index.html), een pagina per algemene code
- Vragen: [stel ze in de discussies](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) of mail naar [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
