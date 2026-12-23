# První kroky

## 1. Vyzkoušejte demo auto

Abyste se mohli rozhlédnout, auto nepotřebujete. Na stránce **Připojit** vyberte **Demo auto**: jezdí, zahřívá se, má uložených pár závad a odpovídá jako skutečný ELM327. Funguje s ním každá stránka.

## 2. Vyberte jazyk a režim

Caruspex se řídí jazykem vašeho systému. V **Nastavení** si můžete vybrat jeden z 18 jazyků a světlý nebo tmavý vzhled; obojí se změní při dalším spuštění.

**Režim pro začátečníky** ukazuje stránky pro běžné použití. **Profesionální režim** přidává dílenské nástroje: stránky KKL, adaptaci, přímé příkazy adaptéru a adresy řídicích jednotek.

## 3. Připojte auto

1. Najděte diagnostickou zásuvku: [průvodce připojením](connect.md) ukáže, kde je ve vašem autě.
2. Zapojte adaptér a zapněte zapalování. Motor může běžet, ale nemusí.
3. Na stránce **Připojit** vyberte druh připojení, nebo nechte Caruspex, ať sám prohledá všechny porty.

Při prvním spuštění se průvodce připojením otevře sám. Každý krok lze přeskočit a průvodce je pak k dispozici v nastavení a na stránce Připojit.

![Stránka Připojit](screenshot-connect.png)

## 4. První pohled na auto

Po připojení Caruspex přečte VIN a řekne, o jaké auto jde. Dobrá místa, kde začít:

- **Kontrola zdraví**: jedno tlačítko, půl minuty, skóre od 0 do 100 a každý ztracený bod je vysvětlený.
- **Co mám teď dělat?**: všechno, co se našlo, roztříděné do tří kroků.
- [Paměť závad](faults.md) a [živé hodnoty](live.md).

![Kontrola zdraví](screenshot-health.png)

## 5. Garáž a zprávy

Každé auto se pozná podle VIN a dostane vlastní záznam v garáži, s historií kontrol a stavů tachometru. Zprávu z kontroly lze uložit jako PDF pro servis.

Garáž si pamatuje i skeny všech řídicích jednotek a ukáže, co se mezi dvěma z nich změnilo: nové a zmizelé chybové kódy, jiný software, jiná řídicí jednotka. Hodí se před návštěvou servisu i po ní.

Garáž si pamatuje i výsledky testů součástí (režim 06), tedy autotestů katalyzátoru, lambda sond a dalších. Od třetího výsledku je vidět, zda hodnota míří ke své mezi, dávno předtím, než se rozsvítí kontrolka.
