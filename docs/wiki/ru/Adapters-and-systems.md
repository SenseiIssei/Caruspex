<!-- en: 9e3b9051 -->
# Адаптеры и системы

## Что где работает

| Адаптер | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 или OBDLink по USB | да | да | да | да, с OTG-кабелем | нет |
| Bluetooth LE | да | да | да | да | да |
| Классический Bluetooth | да | да | только если macOS предоставляет последовательный порт | да | нет |
| Wi-Fi | да | да | да | да | да |
| Кабель KKL (K-линия) | да | да | да | только чтение, с OTG-кабелем | нет |
| Кабель K+DCAN (K-линия) | да | да | да | нет | нет |
| Кабель ENET (BMW, Mini), DoIP | да | да | да | нет | нет |
| ENET-адаптер с собственным Wi-Fi | да | да | да | да | да |
| SLCAN и GVRET по USB | да | да | да | нет | нет |
| SLCAN и GVRET по Wi-Fi | да | да | да | да | да |
| candleLight-адаптеры (CANable, CANtact) | да, без драйвера | как SocketCAN | да, без драйвера | нет | нет |
| SocketCAN | нет | да | нет | нет | нет |
| J2534 PassThru | да | нет | нет | нет | нет |
| Адаптер OpenDIAG (USB или Bluetooth LE) | да | да | да | да, с кабелем OTG | только Bluetooth LE |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET и candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN-адаптеры сначала слушают

SLCAN-, GVRET- и candleLight-адаптеры сначала только слушают. Caruspex берёт ту скорость, которую слышит на шине, и ничего не
отправляет, пока не узнает её. Это касается и грузовиков.

- Если на шине тишина, автоматический поиск ничего не отправляет и сообщает об этом. Тогда кнопка **Подключиться на 500 kbit/s**
  опрашивает машину на скорости, которую используют почти все автомобили.
- J2534, PCAN, Kvaser и SocketCAN здесь так не умеют. Они открываются на той скорости, которую выбрали вы.

## WiCAN и WiCAN PRO

По Wi-Fi WiCAN PRO работает сразу из коробки: подключитесь к его сети и оставьте адрес в Caruspex как есть. На WiCAN в его
собственных настройках должен быть выбран протокол `elm327`.

Bluetooth LE на новых адаптерах обеих моделей выключен, и для него нужно больше шагов:

1. Включите Bluetooth в настройках адаптера. WiCAN PRO требует ваш собственный пароль из шести цифр.
2. На WiCAN PRO там же добавьте ещё соединение между OBD-чипом и Bluetooth.
3. При подключении ваше устройство спросит эти шесть цифр. Без них адаптер не отвечает. WiCAN PRO принимает новое устройство
   только в течение пяти минут после включения Bluetooth или нажатия его кнопки.

На iPhone и на компьютере Caruspex ждёт ввода этих цифр до 30 секунд. Шаги взяты из
[руководства производителя](https://docs.meatpi.com/). Я не проверял это с настоящим WiCAN.

## Известные ограничения

- **OBDLink MX+ на iPhone**: только с версией из TestFlight, с настоящим ещё не проверено, см. [Телефоны и планшеты](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX на iPhone**: невозможно. Он использует классический Bluetooth, который Apple открывает только одобренным адаптерам.
- **K+DCAN**: только режим K-line, без D-CAN.
- **CAN FD**: только через SocketCAN, J2534 и candleLight.
- **candleLight, GVRET и ENET по Wi-Fi**: проверены только на имитированных устройствах, не на настоящих.
- **KKL-кабель на Android-телефоне**: на телефоне и на машине ещё не проверен, поэтому только читает.
- **J2534**: проверено на имитированном драйвере, но ещё не на настоящем устройстве.
- **OBDLink**: один прошёл тест адаптера. Пакетные запросы и дополнительные сети на машине пока не подтверждены.
- **Несколько программ одновременно**: адаптер обслуживает только одну. Закройте другие программы диагностики и приложения на телефоне.
