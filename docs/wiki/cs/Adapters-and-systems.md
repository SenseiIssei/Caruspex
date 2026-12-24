<!-- en: 46830762 -->
# Adaptéry a systémy

## Co kde funguje

| Adaptér | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 nebo OBDLink přes USB | ano | ano | ano | ano, s kabelem OTG | ne |
| Bluetooth LE | ano | ano | ano | ano | ano |
| Klasický Bluetooth | ano | ano | jen když macOS nabídne sériový port | ano | ne |
| Wi-Fi | ano | ano | ano | ano | ano |
| Kabel KKL a K+DCAN (K-linka) | ano | ano | ano | ne | ne |
| Kabel ENET (BMW, Mini), DoIP | ano | ano | ano | ne | ne |
| SLCAN adaptéry | ano | ano | ano | ne | ne |
| SocketCAN | ne | ano | ne | ne | ne |
| J2534 PassThru | ano | ne | ne | ne | ne |
| PEAK PCAN, Kvaser s ovladačem výrobce | ano | jako SocketCAN | ne | ne | ne |

"Ano" znamená, že to Caruspex podporuje. Co bylo skutečně vyzkoušeno s autem, najdete na stránce [Otestovaná auta](Tested-cars.md).

## Co který umí

| Adaptér | Motor (OBD-II) | Všechny řídicí jednotky | Starší vozy koncernu VW | Rychlost |
|---|---|---|---|---|
| ELM327 | ano | většina aut přibližně od roku 2008 | ne | slušná |
| OBDLink (čip STN) | ano | ano, některé dosáhnou i na karosářské sítě Fordu a GM | ne | dobrá |
| Kabel KKL | ne | koncern VW přibližně 1990 až 2004 | ano | pomalá, jako auto |
| ENET, DoIP | ano | ano | ne | velmi dobrá |
| CAN rozhraní | ano | ano, i VW TP 2.0 | jen přes J2534 | velmi dobrá |

## Nastavení jednotlivých druhů

Web má pro každý druh vlastní stránku s ovladači, tipy a typickými problémy:

- [ELM327 přes USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [přes Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [přes Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink a čipy STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [Kabel KKL](https://senseiissei.github.io/Caruspex/en/kkl.html), [kabel K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Známá omezení

- **OBDLink MX+ a LX na iPhonu**: nejde to. Používají klasický Bluetooth, který Apple otevírá jen schváleným výrobcům.
- **K+DCAN**: jen režim K-linky, ne D-CAN.
- **CAN FD**: jen přes SocketCAN a J2534.
- **J2534**: testováno proti simulovanému ovladači, zatím ne se skutečným zařízením.
- **OBDLink**: jeden prošel testem adaptéru. Sdružené dotazy a další sítě zatím na autě potvrzené nejsou.
- **Víc programů najednou**: adaptér obslouží jen jeden. Zavřete ostatní diagnostické programy a aplikace v telefonu.
