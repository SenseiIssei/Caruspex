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
| Vlastní živé hodnoty | jen když importujete seznam | `custom_pids.csv`, `kept_values.json`, vedle nastavení |
| Zprávy z prvního testu KKL | jen když nějakou uložíte | složka `test-reports` ve složce nastavení; VIN a číslo imobilizéru se zkracují, pokud nezaškrtnete políčko |
| Kalibrační data snímače | jen když v garáži přidáte křivku | složka `calibration` vedle `garage.json`, bez data, polohy a VIN |

Kterýkoli z těchto souborů můžete kdykoli smazat. V telefonu může jejich kopii obsahovat záloha systému (Google, iCloud).

## Co se odesílá

Při každé instalaci, i po aktualizaci ze starší verze, se Caruspex jednou zeptá, zda má hledat aktualizace. Teprve po odpovědi "ano" se zeptá GitHubu, zda existuje novější verze, při spuštění a pak každých šest hodin, dokud běží. Nic o vás ani o autě se přitom neodesílá. Bez "ano" nejde na GitHub žádný požadavek. Lze to kdykoli změnit v nastavení v části **Okno a jazyk**. Jinak se Caruspex připojuje k internetu jen tehdy, když odešlete hlášení o problému nebo soubor z celé kontroly (viz níže). Komunikace s adaptérem Wi-Fi, kabelem ENET nebo autem s DoIP zůstává ve vaší místní síti.

Od verze 0.42 existuje ještě jeden požadavek, a to jen když si v palubním počítači vyberete zemi pro cenu paliva. Caruspex pak nejvýše jednou denně stáhne malý soubor s průměrnými cenami všech zemí ze svého webu, který běží na GitHubu. Vybraná země se neodesílá. GitHub vidí vaši IP adresu a verzi Caruspexu.

Aktualizace hledají jen verze zveřejněné na GitHubu; kopie, kterou si sestavíte sami, to nedělá nikdy. Když Caruspex hledá aktualizaci nebo ji stahuje, vidí GitHub jako u každého stahování IP adresu počítače a verzi Caruspexu; Caruspex sám neodesílá ani neukládá nic dalšího a nikdo jiný, ani projekt, to nevidí. Platí pro to prohlášení o ochraně soukromí GitHubu. Aktualizace se stahují jen z vydání repozitáře Caruspex. Tlačítka jako **Nahlásit na GitHubu** jen otevřou prohlížeč; co tam odešlete, je na vás. Při instalaci z F-Droidu se Caruspex neptá a aktualizace nikdy nehledá: přináší je F-Droid.

## iPhone a iPad

Caruspex žádá o Bluetooth, aby dosáhl na adaptér Bluetooth LE, a o místní síť, aby dosáhl na adaptér Wi-Fi. O polohu nikdy nežádá. Od verze 0.42 se verze z TestFlight jednou zeptá, zda smí hledat nové verze na GitHubu, jak je popsáno výše. Jinak se aplikace k internetu připojuje jen tehdy, když odešlete hlášení o problému nebo soubor z celé kontroly; nové verze přicházejí přes Apple. Pokud si nainstalujete testovací verzi přes TestFlight, Apple předává projektu hlášení o pádech, údaje o používání a zpětnou vazbu, kterou pošlete. Platí pro to zásady ochrany soukromí společnosti Apple.

## Android

Do Androidu 11 systém dovolí aplikaci najít adaptéry Bluetooth LE jen s oprávněním k poloze. Caruspex o něj žádá jen z tohoto důvodu a vaši polohu nikdy nečte. Od Androidu 12 žádá místo toho o oprávnění Bluetooth, označené jako nikdy nepoužívané pro polohu. Pokud adaptér s klasickým Bluetooth odmítne spojení, Caruspex se podívá, zda je nainstalovaná aplikace Torque, protože může adaptér obsazovat. Slouží to jen k zobrazení rady na obrazovce.

## Hlášení problémů jen na vyžádání

Když něco nefunguje nebo Caruspex spadne, **Nahlásit problém** vytvoří zprávu ve vašem počítači: verze, systém, jazyk, otevřená stránka, chyba, druh adaptéru a zda je připojený, kolik řídicích jednotek a kódů bylo nalezeno, protokol, značka, model a rok auta a poslední dotazy na auto s odpověďmi. Je v ní také s časem, které stránky jste otevřeli, která tlačítka stiskli a co program právě dělal, ale nikdy to, co jste napsali. Vystřihne se posledních sedm znaků VIN, sériová čísla, číslo imobilizéru, adresy, název adaptéru, vaše poznámky z garáže a domovská složka. **Co se odešle?** ukáže přesně tento text. Můžete ho zkopírovat, uložit nebo nahlásit na GitHubu, kde je veřejný. Na Androidu, iPhonu a Macu je v ní i to, zda Caruspex smí používat Bluetooth. U zařízení s Bluetooth LE obsahuje i technická čísla jeho služeb, bez názvu a adresy. Můžete ji poslat i e-mailem; projekt pak uvidí vaši e-mailovou adresu. Na GitHubu je u ní vidět název vašeho účtu.

**Zkontrolovat celé auto** vše jednou načte a zapíše každý dotaz na adaptér a auto s odpovědí a časem, i když je záznam vypnutý. Caruspex z toho udělá jeden soubor: tento záznam a hlášení jako výše, s chybovými kódy. Odstraní se z něj stejné údaje. Okno ukáže, co v něm je, a nikam neodejde, pokud nestiskneš **Odeslat soubor** nebo ho neuložíš a sám nepředáš dál. Nevyčištěný záznam se smaže, jakmile je soubor hotový, a soubor při zavření okna. V tvém zařízení zůstane jen to, co sis uložil.

**Odeslat anonymně** a **Odeslat soubor** pošlou hlášení nebo soubor na server projektu, a to jen když je stisknete. Server provozuje vývojář Caruspexu (SenseiIssei, dev@senseiissei.dev) a stojí u společnosti IONOS SE v Německu. Hlášení a soubory tam leží nejvýše 30 dní a pak se smažou. Kvůli opravě chyby se kopie může dostat na počítač projektu, i ta se smaže nejpozději po 180 dnech. Přenos je šifrovaný. Server při něm vidí vaši IP adresu, na ochranu před záplavou požadavků ji několik minut drží v paměti a nikam ji nezapisuje. Pokud odeslání zrovna nejde, hlášení čeká nejvýše 30 dní ve vašem zařízení a odejde, jakmile to půjde; do té doby ho můžete smazat v nastavení v části **Moje hlášení**. Soubor nečeká. Vaše e-mailová adresa je v hlášení jen tehdy, když ji sami zadáte, protože chcete odpověď; hlášení pak už není anonymní.

Po opravě se Caruspex zeptá, co to bylo. Odpověď zůstává ve vašem zařízení. Když stisknete **Sdílet**, okno ukáže text dřív, než něco odejde: kód závady, typ auta, díl a větu, kterou jste napsali. Můžete ho anonymně odeslat na výše uvedený server nebo otevřít GitHub v prohlížeči či e-mail; samo se nic neodesílá.

## Odpovědná osoba a vaše práva

Za údaje, které dorazí do projektu, odpovídá:

Jakob Hollwedel<br>
c/o Impressumservice Dein-Impressum<br>
Stettiner Str. 41<br>
35410 Hungen, Deutschland<br>
dev@senseiissei.dev

Caruspex je koníček soukromé osoby, ne firma.

**Právní základ:** Hlášení a soubory zpracovávám s vaším souhlasem (čl. 6 odst. 1 písm. a GDPR), který dáváte stisknutím tlačítka. To, že server krátce drží IP adresu v paměti, se opírá o oprávněný zájem chránit ho před záplavou požadavků (čl. 6 odst. 1 písm. f GDPR). Nemusíte nic odesílat, Caruspex funguje i bez toho.

**Vaše práva:** Můžete požadovat přístup ke svým údajům, nechat je opravit, smazat nebo omezit jejich zpracování, dostat je v běžném formátu a vznést námitku proti zpracování. Souhlas můžete kdykoli do budoucna odvolat. Napište kvůli tomu na adresu výše a uveďte číslo svého hlášení. Bez čísla nelze anonymní hlášení nikomu přiřadit.

**Stížnost:** Můžete podat stížnost u dozorového úřadu pro ochranu osobních údajů, například u toho v místě svého bydliště.

## Programy s umělou inteligencí (server MCP)

Od verze 0.33 může nástroj příkazového řádku `caruspex_cli` sloužit jako server MCP pro programy s umělou inteligencí, například Claude Desktop. Běží jen tehdy, když ho tam sami zapíšete. Caruspex ani při tom nic neposílá na internet, své odpovědi ale předává programu s umělou inteligencí a většina těchto programů je posílá dál poskytovateli umělé inteligence.

Odpovědi obsahují chybové kódy, aktuální hodnoty, značku, model a rok auta, čísla dílů a zkrácený VIN. Celý VIN a sériová čísla v nich jsou jen tehdy, když server spustíte s `--full-ids`. Garáž se nikdy nečte. Co poskytovatel umělé inteligence s odpověďmi dělá, uvádí jeho vlastní zásady ochrany osobních údajů.

Aplikace může tomuto serveru půjčit své připojení, ale jen když v nastavení zapnete **AI čte**, a jen dokud Caruspex nezavřete. Stejné odpovědi pak jdou k umělé inteligenci, vždy se zkráceným VIN, i s `--full-ids`. Značka v titulkovém pruhu ukazuje, že je to zapnuté a co se právě čte. Posledních 20 dotazů je jen v operační paměti.

## Sdílení záznamů bez osobních údajů

Záznamy ze skutečných aut pomáhají Caruspex vylepšit pro víc aut. **Sdílet záznam** připraví kopii a přesně ukáže, co zůstane a co zmizí:

- **Odstraněno**: poslední číslice VIN (všude v souboru), název portu a adresa Bluetooth nebo síťová adresa adaptéru, denní čas, sériová čísla a kódy servisů, čísla imobilizéru a adaptéru.
- **Nikdy v záznamu**: vaše poloha a uživatelská data.
- **Zůstává**: dotazy a odpovědi, typ adaptéru, protokol a datum. Pokud výrobce ukládá sériové číslo na vlastní místo, může v odpovědi zůstat.

Soubor zůstane ve vašem počítači, dokud ho sami neuložíte a nepřiložíte k hlášení na GitHubu. Nic se nenahrává automaticky.

## Testovací program

[Formulář zprávy o testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) se ptá na auto, rok výroby, motor a adaptér. Chce jen zkrácený VIN; nikdy nezveřejňujte celý VIN, registrační značku ani své jméno.

## Caruspex Web

Caruspex Web běží celý v prohlížeči. Stránka načítá jen vlastní soubory z GitHub Pages; jako u každého webu vidí GitHub IP adresu. Adaptér komunikuje jen s otevřenou kartou, chybové kódy se nikam neposílají a po návštěvě se nic neukládá: žádný účet, žádné cookies, žádné počítání. Bezpečnostní pravidla stránky blokují spojení s jakoukoli jinou adresou. Chybové kódy se mažou jen po potvrzení.
