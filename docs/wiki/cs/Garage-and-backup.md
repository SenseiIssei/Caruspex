<!-- en: ad612b92 -->
# Garáž a záloha

Každé auto, které Caruspex viděl, dostane záznam v **Garáži** a pozná se podle VIN. Všechno zůstává ve vašem zařízení.

## Co auto má

| Záložka | Co v ní je |
|---|---|
| Průběh | každá kontrola se skóre, závadami a stavem tachometru; upozornění, když stav tachometru klesl |
| Servis | co je kdy potřeba udělat, podle kilometrů nebo času |
| Jízdy | jízdy z palubního počítače |
| Kniha tankování | tankování; ze dvou plných nádrží vyjde skutečná spotřeba |
| Skeny | poslední skeny všech řídicích jednotek a co se mezi nimi změnilo |
| Testy součástí | jak blízko se vlastní testy auta v čase dostávají ke svým mezím |
| Poznámka | cokoli si chcete zapamatovat |

Starší auta bez VIN v řídicí jednotce nelze znovu rozpoznat.

## Záloha

1. **Zálohovat garáž** uloží všechno do jednoho souboru JSON.
2. **Načíst zálohu** přidá auta z takového souboru. Nic nemaže.

Tak také přenesete svou garáž do jiného počítače. Soubor obsahuje celé VIN a vaše poznámky, proto ho nikde
nezveřejňujte.

**Odebrat** smaže jedno auto i s historií. To nelze vrátit.

## Kde jsou soubory

**Otevřít umístění úložiště** v nastavení otevře složku. Garáž je jeden soubor, `garage.json`. Když ho nelze otevřít,
třeba proto, že ho drží zálohovací program, Caruspex to řekne a zkusí to znovu. Když je poškozený, starý soubor se
ponechá.
