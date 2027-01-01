<!-- en: 9e3b9051 -->
# Adaptéry a systémy

## Co kde funguje

| Adaptér | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 nebo OBDLink přes USB | ano | ano | ano | ano, s kabelem OTG | ne |
| Bluetooth LE | ano | ano | ano | ano | ano |
| Klasický Bluetooth | ano | ano | jen když macOS nabídne sériový port | ano | ne |
| Wi-Fi | ano | ano | ano | ano | ano |
| Kabel KKL (K-linka) | ano | ano | ano | jen čtení, s kabelem OTG | ne |
| Kabel K+DCAN (K-linka) | ano | ano | ano | ne | ne |
| Kabel ENET (BMW, Mini), DoIP | ano | ano | ano | ne | ne |
| Adaptér ENET s vlastní Wi-Fi | ano | ano | ano | ano | ano |
| SLCAN a GVRET přes USB | ano | ano | ano | ne | ne |
| SLCAN a GVRET přes Wi-Fi | ano | ano | ano | ano | ano |
| Adaptéry candleLight (CANable, CANtact) | ano, bez ovladače | jako SocketCAN | ano, bez ovladače | ne | ne |
| SocketCAN | ne | ano | ne | ne | ne |
| J2534 PassThru | ano | ne | ne | ne | ne |
| Adaptér OpenDIAG (USB nebo Bluetooth LE) | ano | ano | ano | ano, s kabelem OTG | jen Bluetooth LE |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET a candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Adaptéry CAN nejdřív poslouchají

Adaptéry SLCAN, GVRET a candleLight zpočátku jen poslouchají. Caruspex převezme přenosovou rychlost, kterou na sběrnici slyší,
a nic neodešle, dokud ji nezná. Platí to i pro nákladní auta.

- Když je na sběrnici ticho, automatické vyhledávání nic neodešle a řekne to. Tlačítko **Připojit rychlostí 500 kbit/s** se pak
  auta zeptá rychlostí, kterou mají skoro všechna auta.
- J2534, PCAN, Kvaser a SocketCAN tohle tady neumějí. Otevřou se s přenosovou rychlostí, kterou jste zvolili.

## WiCAN a WiCAN PRO

Přes Wi-Fi funguje WiCAN PRO tak, jak přijde: připojte se k jeho síti a adresu v Caruspexu nechte, jak je. U WiCAN musí být
protokol v jeho vlastním nastavení `elm327`.

Bluetooth LE je u obou nových adaptérů vypnuté a vyžaduje víc kroků:

1. Zapněte Bluetooth v nastavení adaptéru. WiCAN PRO chce vlastní přístupový kód o šesti číslicích.
2. U WiCAN PRO tam také přidejte spojení mezi čipem OBD a Bluetooth.
3. Při připojení se vaše zařízení zeptá na těch šest číslic. Bez nich adaptér neodpoví. WiCAN PRO přijme nové zařízení jen po
   dobu pěti minut poté, co bylo zapnuto Bluetooth nebo stisknuto jeho tlačítko.

Na iPhonu a na počítači čeká Caruspex na tyto číslice až 30 sekund. Postup pochází z
[návodu výrobce](https://docs.meatpi.com/). Se skutečným WiCAN jsem to nezkoušel.

## Známá omezení

- **OBDLink MX+ na iPhonu**: jen s verzí z TestFlightu a se skutečným zatím nevyzkoušeno, viz [Telefony a tablety](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX na iPhonu**: nejde to. Používá klasický Bluetooth, který Apple otevírá jen schváleným adaptérům.
- **K+DCAN**: jen režim K-linky, ne D-CAN.
- **CAN FD**: jen přes SocketCAN, J2534 a candleLight.
- **candleLight, GVRET a ENET přes Wi-Fi**: vyzkoušeno jen se simulovanými zařízeními, ne se skutečnými.
- **Kabel KKL v telefonu s Androidem**: zatím nevyzkoušeno na telefonu ani na autě, proto jen čte.
- **J2534**: testováno proti simulovanému ovladači, zatím ne se skutečným zařízením.
- **OBDLink**: jeden prošel testem adaptéru. Sdružené dotazy a další sítě zatím na autě potvrzené nejsou.
- **Víc programů najednou**: adaptér obslouží jen jeden. Zavřete ostatní diagnostické programy a aplikace v telefonu.
