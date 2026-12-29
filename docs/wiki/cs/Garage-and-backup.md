<!-- en: 3c0b36cc -->
# Garáž a záloha

Každé auto, které Caruspex viděl, dostane záznam v **Garáži** a obvykle se pozná podle VIN. Všechno zůstává ve vašem zařízení.

## Co auto má

| Záložka | Co v ní je |
|---|---|
| Průběh | každá kontrola se skóre, závadami a stavem tachometru; upozornění, když stav tachometru klesl |
| Servis | co je kdy potřeba udělat, podle kilometrů nebo času; **Do kalendáře** uloží termíny jako soubor pro telefon nebo počítač |
| Jízdy | jízdy z palubního počítače |
| Kniha tankování | tankování; ze dvou plných nádrží vyjde skutečná spotřeba |
| Skeny | poslední skeny všech řídicích jednotek a co se mezi nimi změnilo |
| Testy součástí | jak blízko se vlastní testy auta v čase dostávají ke svým mezím |
| Poznámka | cokoli si chcete zapamatovat, objem palivové nádrže a palivo a objem motoru, které používá palubní počítač |

## Auta bez VIN

Mnoho starších aut VIN nehlásí. Caruspex je pozná podle jiných věcí, například podle sériového čísla řídicí jednotky motoru.
Když si není jistý, zeptá se.

- **Přidat auto bez VIN** takové auto založí ručně.
- **Tento adaptér zůstává trvale v tomto vozidle** přiřadí adaptér k jednomu autu. To pomůže, když auto nehlásí vůbec nic.
- Pokud to bylo špatné auto, **To není toto vozidlo: uložit jako nové auto** to napraví.
- Vyberte model na úvodní stránce. Texty závad a doplňkové hodnoty se pak řídí podle něj, i příště.

## Záloha

1. **Zálohovat garáž** uloží všechno do jednoho souboru JSON.
2. **Načíst zálohu** přidá auta z takového souboru. Nic nemaže a auto, které je v obou,
   se sloučí. U auta, které už v garáži je, se ze zálohy obnoví velikost palivové nádrže a její zdroj, palivo a objem motoru. Pokud se některá hodnota liší, Caruspex vypíše změny a před nahrazením se zeptá. Při zrušení se nic nenačte. Pokud záloha pro některou hodnotu nemá platnou hodnotu, auto si ponechá aktuální hodnotu a Caruspex vás na to upozorní.

Tak také přenesete svou garáž do jiného počítače. Soubor obsahuje celé VIN a vaše poznámky, proto ho nikde
nezveřejňujte.

**Odebrat** smaže jedno auto i s historií. To nelze vrátit.

## Kde jsou soubory

**Otevřít umístění úložiště** v nastavení otevře složku. Garáž je jeden soubor, `garage.json`. Když ho nelze otevřít,
třeba proto, že ho drží zálohovací program, Caruspex to řekne a zkusí to znovu. Když je poškozený, nepřepíše se a poslední tři
kopie se ponechají.
