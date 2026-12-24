<!-- en: e91fa862 -->
# Styl kódu a bezpečnostní pravidla

## Bezpečnostní pravidla

Platí pro všechno, co mluví s autem, a v pull requestu se o nich nediskutuje.

- **Výchozí je čtení.** Připojení, sken a čtení v autě nikdy nic nemění.
- **Co auto přiměje něco udělat, se nejdřív zeptá**, srozumitelně, a nikdy se nespouští samo.
- **Nejdřív si promluvte se mnou** o kódování a zápisu adaptačních hodnot. Bez toho k nim prosím žádný pull request.
- **Nikdy** flashování, zápis do paměti ani kódování brzd nebo řízení.
- **Nikdy** nic kolem imobilizéru, klíčů, stavu tachometru, dat airbagů a údajů o nehodách, tachografů nebo vypínání řízení
  emisí, ani skrytě, ani na zkoušku.
- **Nikdy** obcházení chráněného přístupu ani sbírání nebo hádání přístupových kódů.
- **Dodržujte časování.** Pauzy, které skutečné řídicí jednotky potřebují, zůstávají.
- **Soukromá data zůstávají soukromá.** Žádný VIN, místo ani jméno neopustí zařízení bez akce uživatele.

## Domácí pravidla

- Malé pull requesty: jedna oprava nebo jedna funkce.
- Komentáře vysvětlují *proč*, ne co dělá další řádek.
- V rozhraní srozumitelná slova. Mluví k majiteli auta, ne k inženýrovi.
- Poctivě řekněte, co bylo testováno a co ne.
- Žádné dlouhé pomlčky (U+2014 a U+2013) v kódu, komentářích a textech.
- Žádný kód z projektů pod GPL nebo bez jasné licence.
- Nová závislost potřebuje permisivní licenci. Potom spusťte `python tools/gen_notices.py`.

## Rust a TypeScript

- `cargo fmt` a žádná varování od `clippy`.
- Chyby jsou `Result<T, String>` se zprávou, kterou si uživatel může přečíst.
- `unsafe` jen tam, kde to potřebuje operační systém, v modulech, které ho už mají.
- Parser nesmí nikdy spadnout (panic), ať auto odpoví cokoli.
- Akce ve workflows jsou připnuté na commit, s verzí v komentáři.

Víc v [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) a [crates/README.md](../../crates/README.md).
