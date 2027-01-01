<!-- en: 269796c5 -->
# Časté otázky

### Stojí Caruspex něco?

Ne. Je to svobodný software pod licencí MIT, bez reklam, účtů a placených doplňků.

### Jaký adaptér si mám koupit?

Pro většinu lidí ELM327 na USB s čipem FTDI nebo CH340, nebo OBDLink. Pro iPhone to musí být Bluetooth LE, Wi-Fi nebo OBDLink MX+.
Viz [Výběr adaptéru](Choosing-an-adapter.md).

### Bude to fungovat s mým autem?

Téměř s každým autem, které má OBD-II. Jak zjistit víc, popisuje stránka [Vozidla a pokrytí](Vehicles-and-coverage.md).

### Bylo to testované na mém autě?

Nejspíš zatím ne. Poctivý seznam je na stránce [Otestovaná auta](Tested-cars.md).

### Může Caruspex moje auto poškodit?

Čtení nic nemění. Před těmi několika věcmi, které něco mění, se vás program nejdřív zeptá, viz [Bezpečnost a meze](Safety-and-limits.md).

### Umí kódovat, flashovat, měnit stav tachometru nebo učit klíče?

Tato verze kódovat neumí. Flashování, stav tachometru a klíče: nikdy, viz [Co nikdy nedělá](Safety-and-limits.md#what-it-never-does).

### Existuje aplikace pro iPhone?

Testuje se a v App Storu zatím není. Viz [Telefony a tablety](Phones-and-tablets.md#iphone-and-ipad).

### Potřebuju internet?

Ne. Texty závad, katalog i svolávací akce jsou zabudované. Internet používá jen kontrola aktualizací, a to až po vašem
souhlasu. Hlášení o problému odejde, jen když ho odešlete. Průměrná cena paliva se stahuje, jen když si v palubním počítači vyberete zemi.

### Posílá Caruspex moje data někam?

Sám od sebe ne, viz [Soukromí](Privacy.md).

### Může AI číst moje auto?

Ano, pokud si to sami nastavíte. Co umí a kdo dostane odpovědi, najdete na stránce [Programy s AI](AI-programs.md).

### Proč adaptér hlásí verzi 2.1, a přesto selhává?

Mnoho levných adaptérů tvrdí, že mají novější verzi, než ve skutečnosti mají. Stránka **Adaptér** ukáže, co ten váš
opravdu umí.

### Proč se závada po smazání vrátila?

Protože její příčina trvá. Smazání není oprava, viz
[Závady a co dělat](Faults-and-what-to-do.md#clearing-faults).

### Můžu nechat adaptér zapojený?

Raději ne. Mnoho adaptérů odebírá proud neustále a může vybít 12V baterii, a otevřený adaptér s Bluetooth nebo Wi-Fi
může použít někdo v okolí.

### Existuje verze pro prohlížeč?

[Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html) je prototyp pro Chrome a Edge, který čte a maže
chybové kódy.

### Můžu Caruspex používat ve své dílně nebo ve vlastním programu?

Ano, licence MIT to dovoluje. Některá data mají vlastní licenci, viz
[Zdroje dat a licence](Data-sources-and-licences.md).

### Jak můžu pomoct?

[Zprávou o testu](Tested-cars.md#add-your-car), lepším [překladem](Translations.md),
[hlášením chyby](Reporting-a-problem.md) nebo [kódem](Building-and-testing.md).
