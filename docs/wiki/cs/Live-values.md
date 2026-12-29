<!-- en: e05103cc -->
# Živé hodnoty

## Stránka

**Živé hodnoty** (režim Profesionál) ukazují, co právě měří čidla. Caruspex se auta zeptá, které hodnoty má, takže
vidíte jen to, co vaše auto nabízí.

<img src="../screenshot-live.png" alt="Živé hodnoty s grafem" width="800">

- Zaškrtnuté hodnoty se vykreslí do jednoho grafu, ostatní můžete prohledávat nebo filtrovat.
- Každá hodnota má své minimum, průměr a maximum.
- **Vlastní meze pro varování**: když hodnota některou překročí, na každé stránce se objeví zpráva, na přání i se zvukem.
- **Uložit poslední minuty** dodatečně uchová až deset minut, i když neběželo žádné nahrávání.
- **Uložit záznam** uloží hodnoty do CSV, **Uložit seznam hodnot** uloží, které hodnoty auto nabízí.
- Méně hodnot najednou znamená rychlejší hodnoty. Auta na K-lince jsou z principu pomalá.

## Všechny hodnoty

**Všechny hodnoty** ukáže všechno, co vaše auto poskytuje, s názvem, číslem a jednotkou, na celou obrazovku. Tlačítko je na
úvodní stránce, i v režimu pro začátečníky. Nemusíte si nejdřív nic vybírat.

- Dotazují se jen hodnoty na obrazovce. Když posouváte, posouvá se to s vámi.
- Hodnota, kterou auto třikrát po sobě neposkytne, zmizí. Poslední řádek říká, kolik jich je skrytých, a **Zeptat se znovu**
  je vrátí.

Některá starší auta tvrdí, že žádné hodnoty nemají, a přesto jich několik posílají. Caruspex se pak sám zeptá na ty obvyklé.
Tento způsob zatím nebyl vyzkoušen na skutečném autě.

## Hodnoty výrobce

Kromě standardních hodnot existují sady pro jednotlivé značky a modely, například teplota oleje, tlak v pneumatikách
nebo články baterie. Většina pochází z volného projektu OBDb a nabídnou se samy, když je vaše auto rozpoznáno.

Některé motory vydají pár hodnot jen ve své *rozšířené diagnostické relaci*. V režimu Profesionál ji Caruspex otevře
jen proto, aby je přečetl, označí tyto hodnoty jako **Relace 03** a potom se vrátí zpět. V nastavení to lze vypnout.

Můžete také načíst seznam ve formátu CSV aplikace Torque. Caruspex z něj posílá jen řádky, které **čtou**, a jen na
obvyklé diagnostické adresy. Ostatní řádky vynechá a řekne proč.

Takový seznam může obsahovat vzorce s podmínkami, texty, součty a průměry, viz [Equations](../equations.md) (anglicky).
Tabulka bodů srovná snímač, který měří nerovnoměrně, například ten v palivové nádrži. U hodnoty, která v čase sčítá nebo
vyhlazuje, zvolíte, zda při příštím měření tohoto auta pokračuje odtud.

Tlačítko vedle takové hodnoty ji nastaví pro toto auto: úplně vypnout, číst při každém měření, nebo použít jako
standardní hodnotu. Pokud vaše auto neudává stav paliva obvyklou cestou, vyplní dlaždici, panely a palubní počítač vaše
vlastní hodnota. Hodnota počítaná z jiných si je načte sama.

Vzorec může využít i to, co o autě ví garáž, například `car{TankCapacity}` pro objem nádrže. Všechny názvy
jsou v [Rovnicích](../equations.md).

## Když snímač ukazuje špatně

Ukazatel paliva u některých aut ukazuje půl nádrže, i když to tak není. Pokud víte, který údaj odpovídá jakému množství, tabulka
bodů to napraví. Caruspex může takové body sbírat, zatímco jezdíte a tankujete. Je to vypnuté, dokud to pro auto
nezapnete, v části [Kalibrace](Garage-and-backup.md#calibration) v garáži.

## Panely

Vaše vlastní přístroje, až šest panelů na auto. Každá hodnota může být číslo, kulatý ukazatel, sloupec nebo linka
svého průběhu. Od auta se žádá jen to, co je právě na obrazovce.

## Režim jízdy

Velké hodnoty na jeden pohled. Umí každých 30 sekund hlídat nové závady a číst upozornění nahlas hlasem zařízení.
Zobrazení na čelním skle zrcadlí obraz, pro telefon položený v noci na palubní desce.

> Nastavte si ho, dokud auto stojí. Obsluhovat ho může spolujezdec, řidič nikdy.

## Další stránky pro měření

| Stránka | Co dělá |
|---|---|
| Palubní počítač | vzdálenost, spotřeba, náklady a styl jízdy; jízda se uloží do garáže. Palivo a objem motoru se ukládají pro každé auto |
| Výkon | časy 0 až 100 km/h, 80 až 120 km/h, 0 až 60 mph, čtvrt míle a brzdění, jen na uzavřených silnicích |
| Porovnat jízdy | ukáže uloženou jízdu s nejnižšími a nejvyššími hodnotami nebo položí dvě přes sebe, například před opravou a po ní. V jedné jízdě můžete okamžik pojmenovat pomocí **Označit bod**, skočit zpět na něj a uložit hodnoty kolem něj jako soubor |
| Statistika | minimum, průměr a maximum běžícího měření |

Spotřeba, kterou auto samo nehlásí, se počítá z množství vzduchu a je jen odhadem.
