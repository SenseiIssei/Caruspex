<!-- en: 52865af6 -->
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
| Kalibrace | křivky tohoto vozidla a naměřená data pro ně shromážděná |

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

## Kalibrace

Některé snímače měří něco, co souvisí s hodnotou, kterou chcete vidět, a křivka převádí jedno na druhé: polohu plováku snímače hladiny paliva na palivo v nádrži, napětí baterie na zbývající náboj nebo napětí teplotního snímače na teplotu. `INTERP(expr:'name')` v rovnici čte takovou křivku z pojmenované tabulky vozidla, jejíž body je jinak nutné zadat ručně do `garage.json`.

Karta **Kalibrace** vozidla sbírá naměřená data, ze kterých lze takovou křivku určit. Každé vozidlo může mít více křivek, uložených v `calibration/<car>/<curve>/` vedle `garage.json`.

- **Křivky.** Přidejte křivku z předlohy (hladina paliva, nabití baterie, teplota nebo tlak, vlastní snímač) a změňte její nastavení: název tabulky, snímač osy x s požadavkem, balíčkem a hlavičkou, výstupní jednotku, zda křivka roste nebo klesá, volitelný důvěryhodný rozsah pro snímače s mrtvými zónami, volitelný snímač průtoku, jehož hodnoty se sčítají v čase (spotřeba paliva za čas nebo proud baterie), volitelnou kapacitu, například objem nádrže, a které způsoby záznamu křivka používá. Předloha hladiny paliva přebírá zdroj hladiny paliva a objem nádrže vozidla. Změna snímačů křivky, která už má naměřená data, je odmítnuta, aby se nemíchala data z různých snímačů; místo toho vytvořte další křivku.
- **Sběr dat.** Sběr během jízdy a uchovávání surových hodnot jsou vypnuté, dokud je pro křivku nezapnete. Stavový řádek říká, zda se právě sbírají data, a karta ukazuje, kolik z 8 MiB úložiště vozidla je využito. Když je úložiště plné, sběr se pozastaví a karta nabídne smazání naměřených dat jedné křivky.
- **Ruční záznam.** Vedené měřené kroky: spusťte relaci, počkejte, až se hodnota ustálí, převezměte počáteční hodnotu, přidejte změřené množství, například litry u stojanu, a zaznamenejte další ustálenou hodnotu, kolikrát je potřeba. Referenční body: počkejte, až se hodnota ustálí, a zadejte známou skutečnou hodnotu. Obojí funguje i tehdy, když je sběr během jízdy vypnutý. Vyžadují, aby bylo vybrané vozidlo připojeno.
- **Shromážděná data.** Naměřená data jsou vypsána podle druhu: jízdy, ustálená zastavení, měřené kroky a referenční body. Každé lze vyloučit, znovu zahrnout nebo smazat. Data jedné křivky lze exportovat jako JSON nebo JSONL, což stačí k tomu, abyste si křivku určili sami a zadali ji jako tabulku.

Během jízdy sběrač zaznamenává hodnotu snímače před použitím jakékoli křivky, ukládá krátké úseky jízdy v pohybu a, odděleně, zastavení, při kterých se hodnota ustálila. Uložená naměřená data neobsahují datum, polohu ani VIN. Připojení demo a přehrávání nikdy nečtou ani nezapisují kalibrační data vozidla. **Smazat všechna data** odstraní i kalibrační data.

Sběr běží na pozadí aplikace vždy, když je auto připojené, bez ohledu na otevřenou stránku. Na Androidu Caruspex při aktivním sběru také spustí službu na popředí s tichým trvalým oznámením, takže sběr pokračuje i po přepnutí aplikace nebo vypnutí obrazovky; služba se zastaví po odpojení nebo vypnutí sběru. Android 13 a novější jednou požádá o oprávnění k oznámením, aby bylo možné trvalé oznámení zobrazit. Spuštěný palubní počítač udržuje službu stejným způsobem a služba běží, dokud ji sběr nebo palubní počítač potřebuje. Nastavení **Pokračovat v běhu na pozadí** službu řídí a ve výchozím stavu je zapnuté.

## Rezerva pod nulou

Ukazatel je na nule dříve, než je nádrž prázdná. Caruspex si pamatuje, kolik paliva potom nejvýše ještě přišlo. Obě hodnoty jsou na kartě poznámky u auta a záloha je obsahuje. Po změně údaje ukazatele při prázdné nádrži nebo zdroje hladiny paliva zkontrolujte, zda rezerva stále platí.

To není záruka. Auto se může zastavit dříve a palivové čerpadlo běžící nasucho se poškodí. Natankujte včas.
