<!-- en: 5168727b -->
# Vozidla a pokrytí

## Krátká odpověď

- **Data o motoru a závady** fungují na každém autě s OBD-II nebo EOBD: v USA od roku 1996, v Evropě benzín od roku
  2001 a diesel od roku 2004. K ostatním zemím viz [Japonsko, Čína a Korea](#japan-china-and-korea).
- **Všechny řídicí jednotky** závisejí na značce a roku, viz [Řídicí jednotky](Control-units.md#which-way-reaches-what).
- **Starší vozy** koncernu VW přibližně od roku 1990 fungují s kabelem KKL.
- **Motorky** od Euro 5 fungují s redukčním kabelem pro jejich zásuvku, **nákladní vozy a autobusy** přes SAE J1939.
- V katalogu jsou i vozidla bez diagnostické zásuvky a Caruspex řekne, že není k čemu se připojit.

Stránka **Vozidla** v režimu Profesionál vám u každého modelu řekne, jakou má zásuvku, kde je a která cesta funguje.
Umí také zkontrolovat VIN.

<img src="../screenshot-vehicles.png" alt="Katalog vozidel" width="800">

## Japonsko, Čína a Korea

| Vyrobeno pro | Standardní diagnostika dat o motoru a závad |
|---|---|
| Japonsko | Nové modely od října 2008, starší modely, které se ještě vyrábějí, a dovozy od září 2010. Říká se tam J-OBD II a používá stejnou zásuvku a stejné protokoly. |
| Čína | Povinné od roku 2008, pro všechna benzínová auta prodaná od poloviny roku 2009. |
| Korea | Benzínová auta postupně od roku 2005 a všechna od roku 2007, jak to ministerstvo životního prostředí naplánovalo v roce 2004. |

- **Starší auta** mohou mít stejnou zásuvku, a přesto neodpovídat. Zkusit to nic nestojí: čtení v autě nic nemění.
- **Auta vyrobená pro Japonsko** mají číslo rámu jako `NHP10-1234567` místo VIN se 17 znaky. Kontrola VIN na stránce **Vozidla** jich
  mnoho zná a uvede značku a model. Modelový rok v čísle není.
- **Elektromobily** nemusí poskytovat standardní hodnoty. Co s nimi funguje, najdete na stránce
  [Baterie a elektromobily](Battery-and-electric-cars.md).
- **Úřední technická kontrola** používá vlastní přístroje, v Japonsku od října 2024 také přes tuto zásuvku. Caruspex ji
  nenahrazuje. [Kontrola zdraví](Health-check.md) předem ukáže, zda jsou uložené závady. Před kontrolou adaptér odpojte.
- Zatím nikdo neohlásil test s autem vyrobeným pro některou z těchto zemí. Vaše
  [zpráva o testu](Tested-cars.md#add-your-car) by byla první.

## V číslech

| Co | Kolik |
|---|---:|
| Značky | {{brands}} |
| Modelové generace | {{generations}} |
| Generace s přesným místem zásuvky | {{sockets}} |
| Řídicí jednotky známé podle názvu | {{units}} |
| Rodiny značek těchto řídicích jednotek | {{unit-families}} |

Čísla se počítají z aktuálního zdrojového kódu, takže mohou být trochu napřed před nejnovějším vydáním.

## Být v katalogu neznamená být otestovaný

| Úroveň | Co znamená |
|---|---|
| V katalogu | Caruspex zná model, jeho zásuvku a protokol. |
| Jsou data | Z volných zdrojů pro něj existují adresy řídicích jednotek, kódy nebo hodnoty výrobce. |
| Otestováno | Někdo Caruspex na tomto autě vyzkoušel a nahlásil to, viz [Otestovaná auta](Tested-cars.md). |

Hodně dat pochází ze Spojených států. Výrobce může na autě pro jiný trh používat kód jinak.

## Jak číst seznam pokrytí

[docs/coverage.md](../coverage.md) je anglický seznam pro správce projektu, který si sám generuje `tools/coverage.py`.
Ukazuje, pro jaký podíl generací něco existuje: model z VIN, rozměry, kódy motorů, hodnoty výrobce, řídicí jednotky,
kódy výrobce a zásuvka. Sloupce *weighted* počítají každou generaci tolikrát, jak často jezdí po silnicích, takže
běžné auto váží víc než vzácné. Pod tím je seznam mezer, nejužitečnější jako první.

## Něco chybí nebo je špatně?

Dejte mi vědět [zprávou](Reporting-a-problem.md), nebo to přidejte sami:
[Přidání dat a adaptérů](Adding-data-and-adapters.md).
