<!-- en: 8f9fa835 -->
# Výběr adaptéru

Adaptér je zástrčka mezi diagnostickou zásuvkou auta a vaším počítačem nebo telefonem. Který se hodí, záleží na
**autě** a na **zařízení**, které chcete používat.

## Krátká odpověď

| Vaše auto | Co se hodí |
|---|---|
| Téměř každé auto: v Evropě benzín od roku 2001 a diesel od roku 2004, v USA od roku 1996 | adaptér **ELM327** přes USB, Bluetooth nebo Wi-Fi, nebo **OBDLink** |
| VW, Audi, Seat a Škoda přibližně od roku 1990 do 2004 | **kabel KKL** (VAG 409.1), nejlépe s čipem FTDI: dosáhne na každou řídicí jednotku |
| BMW a Mini od řady F (přibližně od roku 2008) | adaptér ELM327, nebo **kabel ENET** pro všechny řídicí jednotky |
| BMW řady E, pro řídicí jednotky přes K-linku | **kabel K+DCAN** v poloze K-linka, viz [Starší vozy VW a BMW](Older-VW-and-BMW-cars.md) |
| Nákladní vozy a autobusy | adaptér, který umí SAE J1939, nebo surové CAN rozhraní |

| Vaše zařízení | Co funguje |
|---|---|
| Windows | všechno na této stránce |
| Linux, macOS | všechno kromě J2534; na macOS raději USB, Wi-Fi nebo Bluetooth LE |
| Android | Wi-Fi, klasický Bluetooth, Bluetooth LE a USB adaptéry na kabelu OTG; žádné kabely KKL, žádná CAN rozhraní |
| iPhone, iPad | **jen adaptéry Bluetooth LE a Wi-Fi** |

Úplná tabulka je na stránce [Adaptéry a systémy](Adapters-and-systems.md).

## ELM327: USB, Bluetooth, nebo Wi-Fi?

- **USB** je nejspolehlivější: žádné párování a žádné rádio. První volba pro notebook.
- **Bluetooth LE** nepotřebuje párování a je to jediný Bluetooth, který umí použít iPhone.
- **Klasický Bluetooth** mívá většina levných zástrček. Jednou se spáruje PINem, obvykle `1234` nebo `0000`.
- **Wi-Fi** funguje všude bez ovladače, ale zařízení nemá internet, dokud je v síti adaptéru.

## Pozor na klony

Mnoho levných adaptérů tvrdí, že jsou verze 1.5 nebo 2.1, ale umějí jen příkazy mnohem starší verze. Pro motor to
často stačí. Když se děje něco divného, stránka **Adaptér** v režimu Profesionál otestuje, co ten váš opravdu umí:
porovná, co adaptér *hlásí*, s tím, jak se *chová*. Caruspex do adaptéru nikdy nic nezapisuje.

<img src="../screenshot-adapter.png" alt="Test adaptéru porovnávající hlášenou a skutečnou verzi" width="700">

## Kdy se vyplatí OBDLink

Adaptéry OBDLink mají čip STN, který umí všechno, co ELM327, a ještě víc. Caruspex se jím ptá až na 24 živých hodnot
najednou místo 6 a některé modely dosáhnou na další karosářské sítě Fordu (MS-CAN) a General Motors (SW-CAN).

> **OBDLink MX+ a LX s iPhonem v Caruspexu nefungují**, protože používají klasický Bluetooth. OBDLink CX používá
> Bluetooth LE.

## Co nefunguje

- Rozhraní "HEX-USB" s vlastním firmwarem: K-linku nepropouštějí.
- Režim D-CAN kabelů K+DCAN. Caruspex z těchto kabelů používá jen režim K-linky.

Dál: [První připojení](First-connection.md).
