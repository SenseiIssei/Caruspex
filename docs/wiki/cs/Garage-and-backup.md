<!-- en: b21ffc04 -->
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
- **Výpočet křivky.** Karta **Vypočítat a použít křivku** ukazuje používanou tabulku a vypočítaný návrh jako obrázek křivky a u křivek, jejichž vstup a výstup mají stejnou jednotku, také obrázek odchylky (opravená hodnota minus hodnota snímače). Jeho osa y jde od -35 % do +10 % a hodnota pod 0 znamená, že ukazatel ukazuje více než opravená hodnota. Části rozsahu bez dat jsou nakresleny čárkovaně. Karta ukazuje spolehlivost návrhu jako číslo ze 100 (dobrá, střední nebo předběžná), jaká část rozsahu má data, a odhadovanou kapacitu, pokud nějaká je. Vyberte metodu výpočtu z těch, které shromážděná data umožňují, nebo ji nechte na automatické, a stiskněte **Vypočítat nyní**. **Vypočítat křivku na konci každé jízdy** je vypnuté, dokud ho nezapnete; pak konec každé jízdy vypočítá na pozadí nový návrh. Návrh nikdy sám nezmění používanou tabulku.
- **Použití křivky.** **Použít tuto křivku** se jednou zeptá, řekne, že funkce je experimentální, a zapíše návrh do tabulky křivky v Garáži. Tabulka, která tam byla dříve, například zadaná ručně, zůstane uložená jako kopie. **Zahodit** zahodí návrh a ponechá používanou tabulku beze změny. **Zpět k předchozí tabulce** obnoví uloženou kopii, nebo **Zpět k hrubé hodnotě snímače** tabulku odstraní, pokud dříve žádná nebyla. Pokud byla tabulka po použití křivky upravena ručně, zobrazí se před použitím jiného návrhu, návratem k předchozí tabulce a smazáním křivky dotaz; pokud budete pokračovat, upravená tabulka zůstane v Garáži pod názvem, jako je `fuel_level_saved_1`. Smazání používané křivky obnoví tabulku z doby před použitím křivky. Pokud se ukládání nezdaří, nic se nezmění.
- **Hladina paliva 012F.** Dokud se používá křivka paliva, hladina paliva 012F se čte ze senzoru této křivky a prochází používanou tabulkou, takže 012F ukazuje podíl plné nádrže. Senzor je ten uložený v křivce, například hodnota výrobce, nebo samotné 012F. Hodnoty uložené pro auto se nemění. **Použít tuto křivku** je odmítnuto a nic se nezapíše, pokud se nějaká hodnota používá jako standardní hodnota pro hladinu paliva a čte jinou hodnotu než senzor křivky; zpráva tuto hodnotu uvádí. Pokud se taková hodnota nastaví později, zatímco se křivka používá, 012F ukazuje tuto hodnotu místo křivky a karta **Vypočítat a použít křivku** říká, že se používaná křivka paliva nepoužívá pro 012F a proč. Karta to říká také tehdy, když senzor křivky nelze číst jako zdroj 012F, je pro toto auto vypnutý nebo se nečte, když tabulka křivky už není v Garáži, nebo když jiná používaná křivka paliva je ta, kterou 012F sleduje. **Zpět k předchozí tabulce** (nebo **Zpět k hrubé hodnotě snímače**) obnoví uchovanou kopii, nebo odstraní tabulku, pokud předtím žádná nebyla, a přestane používat křivku pro 012F. 012F se pak znovu čte jako dříve: z hodnoty používané jako jeho standardní hodnota, ze zdroje hladiny paliva nalezeného pro auto, nebo z vlastního 012F auta. Křivka, která není křivkou paliva, například křivka baterie, 012F nemění.
- **Výpočet bez aplikace.** Nástroj příkazového řádku umí určit křivku z exportovaného souboru bez aplikace: `caruspex_cli calibrate export.json`. Vypíše určenou tabulku a skóre kvality ze 100. `--method` vybere metodu, `--trusted-min` a `--trusted-max` nahradí důvěryhodný rozsah, `--json` vypíše výsledek jako JSON, `--chart file.svg` zapíše obrázky křivky a odchylky a `--animate file.html` zapíše animaci toho, jak se křivka mění s přibývajícími měřeními. `--reference curve.json` překryje obrázky známou křivkou, jen na posledním snímku animace, pokud není zadáno `--reference-all-frames`.

Během jízdy sběrač zaznamenává hodnotu snímače před použitím jakékoli křivky, ukládá krátké úseky jízdy v pohybu a, odděleně, zastavení, při kterých se hodnota ustálila. Uložená naměřená data neobsahují datum, polohu ani VIN. Připojení demo a přehrávání nikdy nečtou ani nezapisují kalibrační data vozidla. **Smazat všechna data** odstraní i kalibrační data.

Sběr běží na pozadí aplikace vždy, když je auto připojené, bez ohledu na otevřenou stránku. Na Androidu Caruspex při aktivním sběru také spustí službu na popředí s tichým trvalým oznámením, takže sběr pokračuje i po přepnutí aplikace nebo vypnutí obrazovky; služba se zastaví po odpojení nebo vypnutí sběru. Android 13 a novější jednou požádá o oprávnění k oznámením, aby bylo možné trvalé oznámení zobrazit. Spuštěný palubní počítač udržuje službu stejným způsobem a služba běží, dokud ji sběr nebo palubní počítač potřebuje. Nastavení **Pokračovat v běhu na pozadí** službu řídí a ve výchozím stavu je zapnuté.
