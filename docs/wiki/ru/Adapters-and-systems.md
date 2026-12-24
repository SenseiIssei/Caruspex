<!-- en: 46830762 -->
# Адаптеры и системы

## Что где работает

| Адаптер | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 или OBDLink по USB | да | да | да | да, с OTG-кабелем | нет |
| Bluetooth LE | да | да | да | да | да |
| Классический Bluetooth | да | да | только если macOS предоставляет последовательный порт | да | нет |
| Wi-Fi | да | да | да | да | да |
| Кабели KKL и K+DCAN (K-линия) | да | да | да | нет | нет |
| Кабель ENET (BMW, Mini), DoIP | да | да | да | нет | нет |
| SLCAN-адаптеры | да | да | да | нет | нет |
| SocketCAN | нет | да | нет | нет | нет |
| J2534 PassThru | да | нет | нет | нет | нет |
| PEAK PCAN, Kvaser с драйвером производителя | да | как SocketCAN | нет | нет | нет |

«Да» означает, что Caruspex это поддерживает. Что действительно пробовали на машине, указано на странице [Проверенные автомобили](Tested-cars.md).

## Что умеет каждый

| Адаптер | Двигатель (OBD-II) | Все блоки управления | Старые машины концерна VW | Скорость |
|---|---|---|---|---|
| ELM327 | да | большинство машин примерно с 2008 года | нет | средняя |
| OBDLink (чип STN) | да | да, некоторые достают и до кузовных сетей Ford и GM | нет | хорошая |
| KKL-кабель | нет | концерн VW примерно с 1990 по 2004 год | да | медленная, как сама машина |
| ENET, DoIP | да | да | нет | очень хорошая |
| CAN-интерфейс | да | да, в том числе VW TP 2.0 | только через J2534 | очень хорошая |

## Настройка каждого типа

На сайте для каждого типа есть своя страница с драйверами, советами и типичными проблемами:

- [ELM327 по USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [по Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [по Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink и чипы STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL-кабель](https://senseiissei.github.io/Caruspex/en/kkl.html), [кабель K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Известные ограничения

- **OBDLink MX+ и LX на iPhone**: невозможно. Они используют классический Bluetooth, который Apple открывает только одобренным производителям.
- **K+DCAN**: только режим K-line, без D-CAN.
- **CAN FD**: только через SocketCAN и J2534.
- **J2534**: проверено на имитированном драйвере, но ещё не на настоящем устройстве.
- **OBDLink**: один прошёл тест адаптера. Пакетные запросы и дополнительные сети на машине пока не подтверждены.
- **Несколько программ одновременно**: адаптер обслуживает только одну. Закройте другие программы диагностики и приложения на телефоне.
