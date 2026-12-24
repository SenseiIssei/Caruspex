<!-- en: b4c6cc36 -->
# Bezpečnost a meze

Caruspex je bezplatný koníček bez jakékoli záruky, jak říká [licence MIT](../../LICENSE). Používáte ho na vlastní riziko.

## Pravidla pro vás

- **Nikdy ho neobsluhujte za jízdy.** Nastavte si ho, dokud auto stojí. Hodnoty může sledovat spolujezdec.
- Cokoli, co auto přiměje něco udělat, provádějte jen na zaparkovaném a zajištěném autě a jen na autech, na kterých
  smíte pracovat.
- Caruspex nenahrazuje servis. Brzdy, airbagy a řízení patří do rukou odborníků.
- Vysokonapěťový systém elektromobilů nechte na pokoji.

## Co Caruspex v autě může změnit

Všechno ostatní jen čte.

| Co | Kde | Meze |
|---|---|---|
| Mazání chybových kódů | Paměť závad, řídicí jednotky, stránky K-Line | nejdřív se zeptá; jednu řídicí jednotku jen tehdy, když ji našel poslední sken |
| Test akčních členů | kabel KKL | nejdřív se zeptá; jen motor, klimatizace a centrální elektrika; hýbe skutečnými díly |
| Základní nastavení škrticí klapky | kabel KKL | nejdřív se zeptá; jen motor přes KWP1281, jen bloky 060 a 098 |

Z těchto zásahů umí nástroj pro příkazový řádek jen mazání chybových kódů, a to bez dotazu, protože rozhodnutím je samotný příkaz.

Ručně psané příkazy a seznamy vlastních hodnot mohou jen číst. Některé hodnoty potřebují rozšířenou diagnostickou
relaci, kterou Caruspex otevře jen proto, aby je přečetl, viz [Živé hodnoty](Live-values.md#values-of-the-maker).

## Co tato verze nedělá

Nekóduje řídicí jednotky a nezapisuje adaptační hodnoty.

## Co nikdy nedělá

- flashování řídicích jednotek ani zápis do jejich paměti
- stav tachometru, imobilizér, klíče, data airbagů a údaje o nehodách, tachografy
- kódování brzd nebo řízení
- vypínání řízení emisí
- obcházení chráněného přístupu řídicí jednotky, sbírání nebo hádání přístupových kódů

To se nezmění a pull requesty, které by to přidávaly, se zavírají. Mnohé z toho je v řadě zemí nezákonné.

## Meze výsledku

- Chybový kód pojmenovává příznak, ne vždy příčinu.
- Význam může pocházet z jediného zdroje, a pak to aplikace říká.
- Většina aut a adaptérů zatím není potvrzená na skutečném autě, viz [Otestovaná auta](Tested-cars.md).
- Smazání není oprava a může způsobit, že auto nějakou dobu neprojde emisním testem.
