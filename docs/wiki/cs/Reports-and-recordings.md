<!-- en: beef3d2d -->
# Zprávy a záznamy

## Diagnostická zpráva

Zpráva dá na papír vozidlo, kontrolu zdraví, závady, připravenost, freeze frame a testy součástí, pro vás nebo pro servis.

- V aplikaci: z garáže, když je auto připojené, nebo na konci kontroly. Na počítači je to PDF, na telefonu stránka
  HTML, kterou umí zobrazit a vytisknout každý prohlížeč.
- Z terminálu: `caruspex_cli report --port COM5 report.pdf`
- QR kódem lze předat zkrácenou verzi do jiného telefonu. Z VIN ukazuje jen výrobce, model a rok.

Zpráva obsahuje VIN, protože ho servis potřebuje. Než ji pošlete dál, projděte si ji.

## Zpráva o testu

**Načíst vše** na úvodní stránce končí tlačítkem **Vytvořit zprávu o testu**. Je určená pro projekt a neobsahuje VIN
ani registrační značku. Nejdřív uvidíte text a sami se rozhodnete, jestli ho zkopírujete, uložíte, pošlete e-mailem
nebo zveřejníte.

## Záznamy

Záznam obsahuje každý příkaz a každou odpověď jedné relace. Pomáhá najít chybu v Caruspexu i bez vašeho auta.

1. Otevřete dole protokol a stiskněte **Nahrávat**.
2. Udělejte, co chcete zaznamenat, a pak **Ukončit záznam**.
3. **Sdílet záznam** vytvoří kopii pro ostatní a ukáže, co v ní zůstává.

| Z kopie odstraněno | V kopii zůstává |
|---|---|
| poslední číslice VIN, port a adresa adaptéru, denní čas, sériová čísla a kódy servisů | dotazy a odpovědi, typ adaptéru, protokol, datum |

Záznam lze přehrát na stránce **Připojit** nebo pomocí `--replay <file>`, v aplikaci i na příkazovém řádku.

## Protokol

Protokol ukazuje, co si Caruspex a auto říkají. VIN, sériová čísla a adresy jsou v něm skryté, takže je snímek obrazovky
neprozradí. **Kopírovat** vezme s sebou celý text, například pro dotaz na GitHub, a vynechá i název adaptéru. Z VIN zůstane
nanejvýš výrobce, model a rok.

Soubor s protokolem, který můžete zapnout v [nastavení](Settings.md), obsahuje všechno. Nezveřejňujte ho.

## Hodnoty jako CSV

**Živé hodnoty** ukládají soubory CSV, stejně jako `caruspex_cli log`. **Porovnat jízdy** čte obojí.
