<!-- en: 92619711 -->
# Programy s AI

Program s AI na vašem počítači může číst auto přes Caruspex. Ptáte se vlastními slovy, například „Co je s mým autem?“, AI
vybere otázku a Caruspex provede čtení. Funguje to s každým programem, který umí *Model Context Protocol* (MCP).

**Zatím to bylo vyzkoušeno jen s demo autem, se záznamy a se simulovanými adaptéry, ne na skutečném autě.**

## Než začnete

- **Odpovědi jdou do AI, kterou jste si zvolili**, u většiny programů na servery jejího výrobce. Proto je VIN zkrácený
  a sériová čísla se vynechávají. Garáž se nikdy nečte.
- **Jen se zaparkovaným autem**, nikdy za jízdy.
- **AI se může mýlit.** Caruspex říká, co bylo naměřeno. Co si z toho AI vyvodí, je už její věc. Chybový kód označuje obvod,
  ne díl, který máte koupit.

## Nastavení

1. Potřebujete [nástroj pro příkazový řádek](Command-line.md) `caruspex_cli`. Instalátor pro Windows ho přináší s sebou.
2. Zadejte ho ve svém programu s AI jako místní server: celou cestu k `caruspex_cli` jako příkaz a `mcp` jako argument.
   Přesný zápis pro každý program je v [docs/mcp.md](../mcp.md#setting-it-up).
3. Vyzkoušejte to bez auta: požádejte AI, ať se připojí k demo autu.

Program s AI spouští Caruspex sám a zase ho ukončí. Neotevírá se žádný síťový port.

## Co AI umí

| Umí | Potřeba auto |
|---|---|
| vysvětlit chybový kód, najít model a jeho diagnostickou zásuvku, vypsat adaptéry | ne |
| číst závady, živé hodnoty, připravenost monitorů, řídicí jednotky a kontrolu stavu | ano |
| mazat závady motoru a převodovky, jen pokud jste to na začátku povolili | ano |

Není tam kódování, test akčních členů ani ručně zadávaný příkaz. Tyto nástroje tam neexistují.

## Čtení společně s aplikací

Když je Caruspex otevřený a připojený, může AI toto spojení používat, i s adaptéry Bluetooth LE, které sama otevřít neumí.
Zapnete to v [nastavení](Settings.md) pod **AI čte**. Skončí to, když Caruspex zavřete.

- AI tam může jen číst. Mazat tímto způsobem nelze.
- Na co kliknete vy, má přednost. Caruspex můžete minimalizovat nebo pracovat v jiném okně, AI čte dál.
- U auta bez VIN platí i pro AI model, který jste vybrali v Caruspexu.
- Záhlaví okna ukazuje, že je to zapnuté a co se čte. **Co AI přečetla** vypisuje poslední požadavky.

## Povolení mazat závady

Bez argumentu `--allow-clear` a složky nemůže AI nic smazat. S ním Caruspex nejdřív uloží kódy do této složky. Pak váš program
s AI ukáže otázku od Caruspexu s těmito kódy. Platí jen vaše ano na tomto místě, a jen jednou. Nejdřív si přečtěte,
[co mazání dělá](Faults-and-what-to-do.md#clearing-faults).

## Dobré vědět

- Adaptér obsluhuje vždy jen jeden program. Nejdřív odpojte aplikaci, nebo nechte AI číst s ní.
- Adaptér Wi-Fi na jiné adrese než `192.168.0.10:35000` se musí povolit pomocí `--wifi`.
- **Toyota 4Runner z let 2003 a 2004:** přidejte `--no-can`, viz
  [Protokoly](Protocols.md#a-car-that-must-not-be-asked-over-can).
- Všechny argumenty a pomoc s problémy jsou v [docs/mcp.md](../mcp.md).
