<!-- en: 8199679d -->
# Nastavení

Všechno se projeví hned, kromě jazyka a vzhledu, ty se změní při dalším spuštění.

## Běžná nastavení

| Nastavení | Co dělá |
|---|---|
| Režim | Začátečník nebo Profesionál, viz [Jak se vyznat](Finding-your-way-around.md) |
| Otevřít průvodce nastavením | znovu provede od adaptéru k prvnímu připojení |
| Vysoký kontrast, velikost písma | snadnější čtení, i na slunci |
| Po spuštění se hned připojit k naposledy použitému portu | ušetří kliknutí, když používáte stále stejný adaptér |
| Během měření hlídat nové chybové kódy | ptá se každých 30 sekund, na začátku vypnuto |

## Připojení a měření

Tohle je pro problematické adaptéry. Výchozí hodnoty vyhovují téměř každému.

| Nastavení | Výchozí | Kdy ho změnit |
|---|---|---|
| Přenosová rychlost adaptéru | automaticky | znáte rychlost a chcete se připojit rychleji |
| Pořadí protokolů | nejdřív K-linka | *nejdřív CAN* najde novější auta o něco rychleji |
| Trpělivost s adaptérem | 100 % | víc pro líný klon |
| Časování | standardní | *rychlejší* jen s dobrým adaptérem |
| Odstup mezi dvěma dotazy | 20 ms | 0 znamená tak rychle, jak adaptér zvládne |
| Časové okno grafů | 60 s | až jedna hodina |
| Rozšířená diagnostická relace | zapnuto | vypněte ji, když ji nechcete, viz [Živé hodnoty](Live-values.md#values-of-the-maker) |
| Počet pokusů při vytrvalém mazání | 5 | |
| Před smazáním se zeptat | zapnuto | nechte zapnuté |
| Pokračovat v běhu na pozadí (jen Android) | zapnuto | vypněte, pokud se palubní počítač a kalibrace mají zastavit, když aplikace není na obrazovce |

## Okno a jazyk

- **Jazyk**: 20 jazyků, nebo jazyk vašeho systému. **Vzhled**: tmavý, světlý nebo podle systému.
- Kontrola nové verze a **Instalovat aktualizace automaticky**, viz
  [Aktualizace a ověření stažených souborů](Updates-and-verifying-downloads.md).

- **Jednotky** a **Měna**: podle regionu nebo vybrané ručně, například míle, °F, galony a mpg.

## Co patří k jednomu autu

Palivo, objem motoru, objem nádrže, přístrojové desky a vlastní hodnoty nejsou v nastavení. Caruspex je uchovává u každého auta v
[garáži](Garage-and-backup.md) a sám je změní, když se připojíte k jinému autu. Jsou součástí zálohy.

## AI čte

Program s AI na tomto počítači smí používat spojení Caruspexu, jen ke čtení a jen dokud Caruspex nezavřete. Je to vypnuté,
dokud to nezapnete. Co to znamená, najdete na stránce [Programy s AI](AI-programs.md).

## Vaše data

- **Protokol**: záznam komunikace lze také zapisovat do souboru. Na rozdíl od okna soubor nic neskrývá a může obsahovat celý VIN.
- **Otevřít umístění úložiště** ukáže složku se vším, co Caruspex uložil.
- **Smazat všechna data** smaže garáž, kalibrační data, nastavení a zprávy v tomto zařízení. Nelze to vrátit. V autě se nic nemění.
  Soubory, které jste si sami uložili, zůstanou.
