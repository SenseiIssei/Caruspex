<!-- en: 78ec6ef8 -->
# Demo auto

Demo auto je součástí Caruspexu. Je to simulovaný adaptér se simulovaným autem za ním, takže si můžete vyzkoušet
každou stránku bez auta, adaptéru i internetu.

## Jak ho spustit

- V aplikaci: **Připojit**, potom **Demo auto**.
- Z terminálu: `caruspex --demo`, nebo nástrojem pro příkazový řádek `caruspex_cli read --demo`.

## Co simuluje

- Moderní benzínové auto s CAN, které nastartuje, zahřívá se na volnoběh a pak opakuje jízdu: zrychlí, jede
  ustáleně, brzdí, stojí.
- Řídicí jednotku motoru a převodovky s uloženými a předběžnými závadami, freeze frame, připraveností a testy součástí.
- ABS, airbag, přístrojový štít a klimatizaci, které odpovídají jen přes UDS, stejně jako ve skutečném autě.
- Mazání: závady zmizí a testy připravenosti začnou od nuly, přesně jako ve skutečnosti.
- Nákladní vůz s pěti řídicími jednotkami na SAE J1939.
- Pro stránky KKL a BMW jsou v seznamu portů simulovaná auta: Audi A2, BMW E46 a BMW E60.

Auto je vymyšlené. Jeho závady a hodnoty nevypovídají nic o žádném skutečném modelu.

## Pro vývojáře

| Přepínač | Co dělá |
|---|---|
| `CARUSPEX_DEMO_ADAPTER=obdlink-mx` nebo `obdlink-ex` | demo adaptér odpovídá jako OBDLink se svými dalšími sítěmi |
| `CARUSPEX_DEMO_UNPLUG=<seconds>` | po této době vytáhne kabel, abyste viděli, jak vypadá ztracené spojení |

Stejným způsobem lze přehrát i skutečnou relaci, viz [záznamy](Reports-and-recordings.md#recordings).
