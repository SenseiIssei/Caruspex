<!-- en: 0c72e126 -->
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

- Adaptéry Bluetooth LE se v systému nepárují, jen se vyhledávají v Caruspexu.
- Klasické adaptéry se nejdřív spárují v systému, PIN bývá `1234` nebo `0000`.
- Adaptér mluví jen s jedním zařízením. Vypněte Bluetooth na telefonu, který ho používal předtím.
- iPhone: klasický Bluetooth, a s ním OBDLink MX+ a LX, fungovat nemůže, viz
  [Telefony a tablety](Phones-and-tablets.md#iphone-and-ipad).

### Wi-Fi

- Nejdřív se připojte k síti adaptéru. To, že tam není internet, je normální.
- Většina používá `192.168.0.10:35000`, některé `192.168.4.1:35000`.
- iPhone: povolte přístup k místní síti. Android: zůstaňte v síti, i když nemá internet.

## Adaptér odpovídá, auto ne

- Je zapalování zapnuté? Pak jednou nastartujte motor: některá auta odpovídají až potom.
- Má auto vůbec OBD-II? Viz [Vozidla a pokrytí](Vehicles-and-coverage.md).
- Klonu může chybět protokol vašeho auta. Stránka **Adaptér** v režimu Profesionál to otestuje.
- VW, Audi, Seat a Škoda přibližně před rokem 2004 často potřebují [kabel KKL](Older-VW-and-BMW-cars.md).
- Není spálená pojistka diagnostické zásuvky nebo zapalovače? Pak nesvítí ani kontrolka adaptéru.

## Spojení se přerušuje

- USB: bez rozbočovače, jiný kabel. Bluetooth a Wi-Fi: dejte počítač blíž.
- U pomalého klonu zvyšte v nastavení **Trpělivost s adaptérem**.
- Když se vypne zapalování, mnoho aut komunikaci ukončí. To je normální.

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
