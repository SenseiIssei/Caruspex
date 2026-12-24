<!-- en: 842b7778 -->
# Caruspex

**Caruspex přečte, co má vaše auto uložené, a vysvětlí to srozumitelně.** Je to bezplatný diagnostický program pro auta,
motorky a nákladní vozy: zapojíte adaptér do diagnostické zásuvky, připojíte se a vidíte závady, co znamenají, jak moc
spěchají a co dělat dál. Běží na Windows, Linuxu, macOS a Androidu, umí 18 jazyků a funguje bez účtu, bez reklam
a bez internetu. Aplikace pro iPhone se testuje.

Tato wiki popisuje verzi **{{version}}**.

<img src="../screenshot-overview.png" alt="Úvodní stránka Caruspexu s demo autem" width="800">

## Pro koho to je

- **Majitelé aut**, kteří chtějí vědět, co znamená kontrolka, ještě než pojedou do servisu.
- **Lidé, kteří kupují ojeté auto** a chtějí se podívat, co se skrývá za čerstvě smazanou pamětí závad.
- **Domácí kutilové**, kteří potřebují živé hodnoty, všechny řídicí jednotky a měřicí bloky starších vozů koncernu Volkswagen.
- **Vývojáři**, kteří chtějí otevřené diagnostické jádro v Rustu, nástroj pro příkazový řádek nebo volně dostupná data o autech.

## Kde začít

| Chci ... | Stránka |
|---|---|
| program nainstalovat | [Instalace](Installation.md) |
| vědět, jaký adaptér koupit | [Výběr adaptéru](Choosing-an-adapter.md) |
| poprvé se připojit k autu | [První připojení](First-connection.md) |
| rozhlédnout se bez auta | [Demo auto](Demo-car.md) |
| porozumět chybovému kódu | [Závady a co dělat](Faults-and-what-to-do.md) |
| vědět, jestli je moje auto podporované | [Vozidla a pokrytí](Vehicles-and-coverage.md) |
| opravit připojení, které nefunguje | [Řešení potíží](Troubleshooting.md) |
| použít ho ve skriptu | [Příkazový řádek](Command-line.md) |
| sestavit ho nebo upravit | [Sestavení a testy](Building-and-testing.md) |

## Všechno v této wiki

{{map}}

## Nejdřív si prosím přečtěte

- **Zatím bylo vyzkoušeno jen několik skutečných aut.** Většina Caruspexu se testuje proti simulovaným řídicím jednotkám.
  Poctivý seznam je na stránce [Otestovaná auta](Tested-cars.md) a zpráva z vašeho auta hodně pomůže.
- **Caruspex většinou jen čte.** Co v autě dokáže změnit a co nikdy nedělá, najdete na stránce
  [Bezpečnost a meze](Safety-and-limits.md).
- **Nikdy ho neobsluhujte za jízdy.** Všechno si nastavte, dokud auto stojí.

## Další místa

- [Stáhnout nejnovější vydání](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Web s dokumentací](https://senseiissei.github.io/Caruspex/en/index.html) v 18 jazycích
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), prototyp pro Chrome a Edge, který není potřeba instalovat
- [Databáze chybových kódů](https://senseiissei.github.io/Caruspex/en/dtc/index.html), jedna stránka pro každý obecný kód
- Otázky: [zeptejte se v diskuzích](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) nebo napište na [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
