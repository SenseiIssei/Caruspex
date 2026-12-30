# Caruspex na iPhonu a iPadu

Aplikace je zdarma a testuje se přes TestFlight od Applu. V App Storu zatím není.

[Připojit se v TestFlightu](https://testflight.apple.com/join/R3R5avF2)

## Jak ji získat

1. Nainstalujte si [TestFlight](https://apps.apple.com/app/testflight/id899247664), bezplatnou aplikaci od Applu. Caruspex potřebuje iOS 15 nebo novější.
2. Otevřete [pozvánku](https://testflight.apple.com/join/R3R5avF2) na stejném zařízení a nainstalujte Caruspex odtud.
3. Spusťte Caruspex. Vestavěné demo auto funguje bez adaptéru.

Nové verze přicházejí přes TestFlight. Každá testovací verze funguje 90 dní.

## Které adaptéry fungují

| Funguje | Nefunguje |
|---|---|
| Bluetooth LE, například Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Klasické Bluetooth: levné zástrčky s PINem, OBDLink LX |
| Adaptéry Wi-Fi | Kabely USB, KKL a síťové |
| OBDLink MX+, se skutečným zatím nevyzkoušeno, viz níže | |

iOS se jednou zeptá na Bluetooth a jednou na místní síť. Podle adaptéru Caruspex potřebuje jedno z toho.

Nepárujte adaptér v nastavení iOS, Caruspex ho najde sám. O spárování žádají jen OBDLink CX a WiCAN.

Výjimkou je **OBDLink MX+**: nejdřív ho spárujte v nastavení iPhonu v části Bluetooth a potom ho vyhledejte v Caruspexu. Verze z TestFlightu ho umí použít, se skutečným MX+ to ale zatím nikdo nevyzkoušel. Forky a vlastní sestavení ho použít nemohou, o to byste museli požádat OBDLink sami.

Zatím se aplikace z iPhonu připojila k jednomu skutečnému autu, přes Bluetooth LE. [Zpráva z testu](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) pomůže všem, i když něco nefunguje.
