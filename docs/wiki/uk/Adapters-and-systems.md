<!-- en: 46830762 -->
# Адаптери та системи

## Що де працює

| Адаптер | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 або OBDLink через USB | так | так | так | так, з OTG-кабелем | ні |
| Bluetooth LE | так | так | так | так | так |
| Класичний Bluetooth | так | так | лише якщо macOS надає послідовний порт | так | ні |
| Wi-Fi | так | так | так | так | так |
| KKL- та K+DCAN-кабель (K-лінія) | так | так | так | ні | ні |
| Кабель ENET (BMW, Mini), DoIP | так | так | так | ні | ні |
| SLCAN-адаптери | так | так | так | ні | ні |
| SocketCAN | ні | так | ні | ні | ні |
| J2534 PassThru | так | ні | ні | ні | ні |
| PEAK PCAN, Kvaser з драйвером виробника | так | як SocketCAN | ні | ні | ні |

"Так" означає, що Caruspex це підтримує. Що справді пробували на авто, написано на сторінці [Перевірені авто](Tested-cars.md).

## Що вміє кожен

| Адаптер | Двигун (OBD-II) | Усі блоки керування | Старі авто концерну VW | Швидкість |
|---|---|---|---|---|
| ELM327 | так | більшість авто приблизно з 2008 року | ні | середня |
| OBDLink (чип STN) | так | так, деякі дістають і до кузовних мереж Ford та GM | ні | добра |
| KKL-кабель | ні | концерн VW приблизно з 1990 по 2004 рік | так | повільна, як саме авто |
| ENET, DoIP | так | так | ні | дуже добра |
| CAN-інтерфейс | так | так, також VW TP 2.0 | лише через J2534 | дуже добра |

## Налаштування кожного виду

На сайті є окрема сторінка для кожного виду: драйвери, поради й типові проблеми.

- [ELM327 через USB](https://senseiissei.github.io/Caruspex/en/elm327-usb.html), [через Bluetooth](https://senseiissei.github.io/Caruspex/en/elm327-bluetooth.html), [через Wi-Fi](https://senseiissei.github.io/Caruspex/en/elm327-wifi.html)
- [OBDLink та чипи STN](https://senseiissei.github.io/Caruspex/en/obdlink-stn.html)
- [KKL-кабель](https://senseiissei.github.io/Caruspex/en/kkl.html), [Кабель K+DCAN](https://senseiissei.github.io/Caruspex/en/kdcan.html)
- [ENET](https://senseiissei.github.io/Caruspex/en/enet.html), [DoIP](https://senseiissei.github.io/Caruspex/en/doip.html)
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## Відомі обмеження

- **OBDLink MX+ та LX на iPhone**: неможливо. Вони використовують класичний Bluetooth, який Apple відкриває лише схваленим виробникам.
- **K+DCAN**: лише режим K-лінії, без D-CAN.
- **CAN FD**: лише через SocketCAN та J2534.
- **J2534**: тестувався з імітованим драйвером, зі справжнім пристроєм ще ні.
- **OBDLink**: один пристрій пройшов тест адаптера. Пакетні запити та додаткові мережі на авто ще не підтверджені.
- **Кілька програм одночасно**: адаптер обслуговує лише одну. Закрийте інші діагностичні програми та застосунки в телефоні.
