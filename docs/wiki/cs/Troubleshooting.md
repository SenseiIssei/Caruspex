<!-- en: de5d4a3d -->
# Řešení potíží

Nejdřív zkuste [demo auto](Demo-car.md). Když funguje, je Caruspex v pořádku a problém je mezi počítačem a autem.

## Rychlý kontrolní seznam

1. Je zapalování **zapnuté**? Jinak většina řídicích jednotek spí.
2. Je adaptér zasunutý až na doraz? Rozsvítí se jeho kontrolka?
3. Nepoužívá adaptér jiný diagnostický program nebo aplikace v telefonu? Zavřete je.
4. Vytáhněte adaptér, počkejte deset sekund a zasuňte ho znovu.
5. Zkuste v [nastavení](Settings.md#connection-and-measuring) opačné pořadí protokolů.

## Adaptér se nenajde

### Neobjeví se žádný port

- Některé kabely jen nabíjejí. Zkuste jiný.
- Windows: otevřete Správce zařízení. Adaptér by se měl objevit pod **Porty (COM a LPT)**. Pokud je pod *Ostatní
  zařízení*, chybí ovladač. FTDI a CH340 se obvykle nainstalují samy; pro CP210x a PL2303 ho stáhněte od výrobce čipu.
- Linux: váš uživatel musí být ve skupině `dialout`, viz [Instalace](Installation.md#linux).

### Bluetooth

- Adaptéry Bluetooth LE se v systému nepárují, jen se vyhledávají v Caruspexu. OBDLink CX a
  [WiCAN](Adapters-and-systems.md#wican-and-wican-pro) požádají o párování při připojení.
- Adaptér se připojí, ale neodpovídá: zavřete ostatní aplikace OBD. Na Androidu zrušte párování, adaptér znovu zasuňte a
  spárujte ho ještě jednou.
- Klasické adaptéry se nejdřív spárují v systému, PIN bývá `1234` nebo `0000`.
- Adaptér mluví jen s jedním zařízením. Vypněte Bluetooth na telefonu, který ho používal předtím.
- iPhone: OBDLink MX+ nejdřív spárujte v nastavení iPhonu, potřebuje verzi z TestFlightu. Jiné adaptéry s klasickým Bluetooth, například OBDLink LX, fungovat nemohou, viz
  [Telefony a tablety](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Nejdřív se připojte k síti adaptéru. To, že tam není internet, je normální.
- Většina používá `192.168.0.10:35000`. Když to necháte tak, Caruspex zkusí i další známé adresy, ale jen v síti, ve které je
  vaše zařízení. Pokud má ten váš jinou, zadejte ji.
- iPhone: povolte přístup k místní síti. Android: zůstaňte v síti, i když nemá internet.

## Adaptér odpovídá, auto ne

- Je zapalování zapnuté? Pak jednou nastartujte motor: některá auta odpovídají až potom.
- Má auto vůbec OBD-II? Viz [Vozidla a pokrytí](Vehicles-and-coverage.md).
- Klonu může chybět protokol vašeho auta. Stránka **Adaptér** v režimu Profesionál to otestuje.
- VW, Audi, Seat a Škoda přibližně před rokem 2004 často potřebují [kabel KKL](Older-VW-and-BMW-cars.md).
- Není spálená pojistka diagnostické zásuvky nebo zapalovače? Pak nesvítí ani kontrolka adaptéru.

## Adaptér CAN hlásí, že je na sběrnici ticho

- Je zapnuté zapalování? Spící auto nic neposílá.
- Mnoho novějších aut na diagnostické zásuvce nic neříká, dokud se jich někdo nezeptá. Stiskněte
  **Připojit rychlostí 500 kbit/s**.
- Pokud jste zvolili přenosovou rychlost a auto běží na jiné, Caruspex nic neodešle a řekne tu správnou.

## Spojení se přerušuje

- Přes Bluetooth a Wi-Fi se Caruspex zkouší připojit znovu sám, po prvních čtyřech pokusech každou minutu. Ukončit to můžete
  tlačítkem.
- USB: bez rozbočovače, jiný kabel. Bluetooth a Wi-Fi: dejte počítač blíž.
- U pomalého klonu zvyšte v nastavení **Trpělivost s adaptérem**.
- Když se vypne zapalování, mnoho aut komunikaci ukončí. To je normální. Caruspex se pak ptá čím dál méně často a po 15 minutách
  přestane.

## Síťový kabel nic nenajde

- Po zapojení počkejte až minutu, než počítač dostane adresu začínající `169.254`.
- Vyhledávání může blokovat firewall. Zadejte adresu auta ručně, nebo Caruspexu povolte místní síť.

## Živé hodnoty jsou pomalé nebo chybějí

- Zaškrtněte méně hodnot. Auta na K-lince zvládnou jen několik za sekundu.
- O tom, které hodnoty vydá, rozhoduje auto. Co není v seznamu, to nenabízí.

## Systém odmítne program spustit

Windows a macOS varují, protože balíčky nemají placený certifikát. Na co kliknout, najdete na stránce
[Instalace](Installation.md#windows).

## Nic nepomáhá

Nahrajte záznam a [nahlaste problém](Reporting-a-problem.md).
