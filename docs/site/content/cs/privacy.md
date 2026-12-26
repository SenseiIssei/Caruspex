# Soukromí

Caruspex pracuje ve vašem počítači. Nemá účet, cloud ani sledování.

## Co se ukládá

Všechno zůstává ve vašem počítači:

| Co | Kdy | Kde |
|---|---|---|
| Nastavení | vždy | složka nastavení vašeho systému (ukáže ji tlačítko **Otevřít umístění úložiště** v nastavení) |
| Garáž: VIN, auto, kontroly, stavy tachometru, posledních deset skenů všech řídicích jednotek (čísla dílů, verze softwaru, chybové kódy), posledních dvacet výsledků testů součástí (režim 06), poslední fungující připojení, podle čeho se rozeznají auta bez VIN (sériové číslo a software řídicích jednotek), adaptéry přiřazené k autu | po připojení auta | vedle nastavení, ve složce dat Caruspexu |
| Co Caruspex zapsal do auta (zatím jen demo auto): čas, VIN, číslo dílu řídicí jednotky, stará a nová hodnota, chybové kódy předtím a potom | jen když necháte něco zapsat | složka `writes` vedle garáže |
| Záznamy a soubory CSV | jen když je spustíte | tam, kam je uložíte |
| Poslední minuty živých hodnot, nejvýše deset | při měření živých hodnot | jen v paměti, do připojení dalšího auta nebo zavření Caruspexu |
| Soubor kalendáře s termíny servisu: název auta, servisní úkony s poznámkami, bez VIN | jen když ho uložíte | tam, kam ho uložíte |
| Soubor protokolu | jen pokud ho zapnete v nastavení | cesta, kterou si zvolíte |
| Zprávy o pádu | jen když Caruspex spadne | složka `crash-reports` vedle garáže |
| Hlášení problémů | jen když hlášení musí čekat na internet, a čísla odeslaných hlášení | složka `problem-reports` vedle garáže |
| Vlastní živé hodnoty | jen když importujete seznam | `custom_pids.csv`, vedle nastavení |
| Zprávy z prvního testu KKL | jen když nějakou uložíte | složka `test-reports` ve složce nastavení; VIN a číslo imobilizéru se zkracují, pokud nezaškrtnete políčko |

Kterýkoli z těchto souborů můžete kdykoli smazat.

## Co se odesílá

Při každé instalaci, i po aktualizaci ze starší verze, se Caruspex jednou zeptá, zda má hledat aktualizace. Teprve po odpovědi "ano" se zeptá GitHubu, zda existuje novější verze, při spuštění a pak každých šest hodin, dokud běží. Nic o vás ani o autě se přitom neodesílá. Bez "ano" nejde na GitHub žádný požadavek. Lze to kdykoli změnit v nastavení v části **Okno a jazyk**. Jinak se Caruspex k internetu nepřipojuje. Komunikace s adaptérem Wi-Fi, kabelem ENET nebo autem s DoIP zůstává ve vaší místní síti.

Aktualizace hledají jen verze zveřejněné na GitHubu; kopie, kterou si sestavíte sami, to nedělá nikdy. Když Caruspex hledá aktualizaci nebo ji stahuje, vidí GitHub jako u každého stahování IP adresu počítače a verzi Caruspexu; Caruspex sám neodesílá ani neukládá nic dalšího a nikdo jiný, ani projekt, to nevidí. Platí pro to prohlášení o ochraně soukromí GitHubu. Aktualizace se stahují jen z vydání repozitáře Caruspex. Tlačítka jako **Nahlásit na GitHubu** jen otevřou prohlížeč; co tam odešlete, je na vás.

## iPhone a iPad

Caruspex žádá o Bluetooth, aby dosáhl na adaptér Bluetooth LE, a o místní síť, aby dosáhl na adaptér Wi-Fi. O polohu nikdy nežádá. Aplikace nehledá aktualizace a nepřipojuje se k internetu; nové verze přicházejí přes Apple. Pokud si nainstalujete testovací verzi přes TestFlight, Apple předává projektu hlášení o pádech, údaje o používání a zpětnou vazbu, kterou pošlete. Platí pro to zásady ochrany soukromí společnosti Apple.

## Android

Do Androidu 11 systém dovolí aplikaci najít adaptéry Bluetooth LE jen s oprávněním k poloze. Caruspex o něj žádá jen z tohoto důvodu a vaši polohu nikdy nečte. Od Androidu 12 žádá místo toho o oprávnění Bluetooth, označené jako nikdy nepoužívané pro polohu.

## Hlášení problémů jen na vyžádání

Když něco nefunguje nebo Caruspex spadne, **Nahlásit problém** vytvoří zprávu ve vašem počítači: verze, systém, jazyk, otevřená stránka, chyba, druh adaptéru a zda je připojený, kolik řídicích jednotek a kódů bylo nalezeno, protokol, značka, model a rok auta a poslední dotazy na auto s odpověďmi. Vystřihne se posledních šest znaků VIN, sériová čísla, číslo imobilizéru, adresy, název adaptéru, vaše poznámky z garáže a domovská složka. **Co se odešle?** ukáže přesně tento text. Můžete ho zkopírovat, uložit nebo nahlásit na GitHubu, kde je veřejný. Na Androidu, iPhonu a Macu je v ní i to, zda Caruspex smí používat Bluetooth. Můžete ji poslat i e-mailem; projekt pak uvidí vaši e-mailovou adresu.

Sám Caruspex zprávy zatím odesílat neumí, protože pro ně ještě není server. Jakmile bude, objeví se v okně i **Odeslat anonymně**. Předtím tato stránka uvede, kdo server provozuje, kde stojí a jak dlouho se zprávy uchovávají.

## Programy s umělou inteligencí (server MCP)

Od verze 0.33 může nástroj příkazového řádku `caruspex_cli` sloužit jako server MCP pro programy s umělou inteligencí, například Claude Desktop. Běží jen tehdy, když ho tam sami zapíšete. Caruspex ani při tom nic neposílá na internet, své odpovědi ale předává programu s umělou inteligencí a většina těchto programů je posílá dál poskytovateli umělé inteligence.

Odpovědi obsahují chybové kódy, aktuální hodnoty, značku, model a rok auta, čísla dílů a zkrácený VIN. Celý VIN a sériová čísla v nich jsou jen tehdy, když server spustíte s `--full-ids`. Garáž se nikdy nečte. Co poskytovatel umělé inteligence s odpověďmi dělá, uvádí jeho vlastní zásady ochrany osobních údajů.

Aplikace může tomuto serveru půjčit své připojení, ale jen když v nastavení zapnete **AI čte**, a jen dokud Caruspex nezavřete. Stejné odpovědi pak jdou k umělé inteligenci, vždy se zkráceným VIN, i s `--full-ids`. Značka v titulkovém pruhu ukazuje, že je to zapnuté a co se právě čte. Posledních 20 dotazů je jen v operační paměti.

## Sdílení záznamů bez osobních údajů

Záznamy ze skutečných aut pomáhají Caruspex vylepšit pro víc aut. **Sdílet záznam** připraví kopii a přesně ukáže, co zůstane a co zmizí:

- **Odstraněno**: poslední číslice VIN (všude v souboru), název portu a adresa Bluetooth nebo síťová adresa adaptéru, denní čas.
- **Nikdy v záznamu**: vaše poloha a uživatelská data.
- **Zůstává**: dotazy a odpovědi, typ adaptéru, protokol a datum.

Soubor zůstane ve vašem počítači, dokud ho sami neuložíte a nepřiložíte k hlášení na GitHubu. Nic se nenahrává automaticky.

## Testovací program

[Formulář zprávy o testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) se ptá na auto, rok výroby, motor a adaptér. Chce jen zkrácený VIN; nikdy nezveřejňujte celý VIN, registrační značku ani své jméno.

## Caruspex Web

Caruspex Web běží celý v prohlížeči. Stránka načítá jen vlastní soubory z GitHub Pages; jako u každého webu vidí GitHub IP adresu. Adaptér komunikuje jen s otevřenou kartou, chybové kódy se nikam neposílají a po návštěvě se nic neukládá: žádný účet, žádné cookies, žádné počítání. Bezpečnostní pravidla stránky blokují spojení s jakoukoli jinou adresou. Chybové kódy se mažou jen po potvrzení.
