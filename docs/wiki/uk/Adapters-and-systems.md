<!-- en: 9e3b9051 -->
# Адаптери та системи

## Що де працює

| Адаптер | Windows | Linux | macOS | Android | iPhone |
|---|---|---|---|---|---|
| ELM327 або OBDLink через USB | так | так | так | так, з OTG-кабелем | ні |
| Bluetooth LE | так | так | так | так | так |
| Класичний Bluetooth | так | так | лише якщо macOS надає послідовний порт | так | ні |
| Wi-Fi | так | так | так | так | так |
| KKL-кабель (K-лінія) | так | так | так | лише читання, з OTG-кабелем | ні |
| K+DCAN-кабель (K-лінія) | так | так | так | ні | ні |
| Кабель ENET (BMW, Mini), DoIP | так | так | так | ні | ні |
| ENET-адаптер із власним Wi-Fi | так | так | так | так | так |
| SLCAN та GVRET через USB | так | так | так | ні | ні |
| SLCAN та GVRET через Wi-Fi | так | так | так | так | так |
| candleLight-адаптери (CANable, CANtact) | так, без драйвера | як SocketCAN | так, без драйвера | ні | ні |
| SocketCAN | ні | так | ні | ні | ні |
| J2534 PassThru | так | ні | ні | ні | ні |
| Адаптер OpenDIAG (USB або Bluetooth LE) | так | так | так | так, з кабелем OTG | лише Bluetooth LE |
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
- [J2534](https://senseiissei.github.io/Caruspex/en/j2534.html), [SLCAN, GVRET і candleLight](https://senseiissei.github.io/Caruspex/en/slcan.html), [SocketCAN](https://senseiissei.github.io/Caruspex/en/socketcan.html), [PCAN](https://senseiissei.github.io/Caruspex/en/pcan.html), [Kvaser](https://senseiissei.github.io/Caruspex/en/kvaser.html)

## CAN-адаптери спочатку слухають

SLCAN-, GVRET- та candleLight-адаптери спочатку лише слухають. Caruspex бере ту швидкість, яку чує на шині, і нічого не
надсилає, доки не дізнається її. Це стосується й вантажівок.

- Якщо на шині тиша, автоматичний пошук нічого не надсилає і повідомляє про це. Тоді кнопка **Підключитися на 500 kbit/s**
  опитує авто на швидкості, яку мають майже всі автомобілі.
- J2534, PCAN, Kvaser і SocketCAN тут так не вміють. Вони відкриваються на тій швидкості, яку обрали ви.

## WiCAN і WiCAN PRO

Через Wi-Fi WiCAN PRO працює одразу з коробки: під'єднайтеся до його мережі й залиште адресу в Caruspex як є. На WiCAN у його
власних налаштуваннях має бути вибраний протокол `elm327`.

Bluetooth LE на нових адаптерах обох моделей вимкнено, і для нього потрібно більше кроків:

1. Увімкніть Bluetooth у налаштуваннях адаптера. WiCAN PRO вимагає ваш власний пароль із шести цифр.
2. На WiCAN PRO там же додайте ще з'єднання між OBD-чипом і Bluetooth.
3. Під час підключення ваш пристрій запитає ці шість цифр. Без них адаптер не відповідає. WiCAN PRO приймає новий пристрій
   лише протягом п'яти хвилин після ввімкнення Bluetooth або натискання його кнопки.

На iPhone та на комп'ютері Caruspex чекає на ці цифри до 30 секунд. Кроки взяті з
[посібника виробника](https://docs.meatpi.com/). Я не перевіряв це зі справжнім WiCAN.

## Відомі обмеження

- **OBDLink MX+ на iPhone**: лише з версією з TestFlight, зі справжнім ще не перевірено, див. [Телефони та планшети](Phones-and-tablets.md#iphone-and-ipad).
- **OBDLink LX на iPhone**: неможливо. Він використовує класичний Bluetooth, який Apple відкриває лише схваленим адаптерам.
- **K+DCAN**: лише режим K-лінії, без D-CAN.
- **CAN FD**: лише через SocketCAN, J2534 і candleLight.
- **candleLight, GVRET та ENET через Wi-Fi**: перевірено лише на імітованих пристроях, не на справжніх.
- **KKL-кабель на Android-телефоні**: на телефоні та на авто ще не перевірено, тому лише читає.
- **J2534**: тестувався з імітованим драйвером, зі справжнім пристроєм ще ні.
- **OBDLink**: один пристрій пройшов тест адаптера. Пакетні запити та додаткові мережі на авто ще не підтверджені.
- **Кілька програм одночасно**: адаптер обслуговує лише одну. Закрийте інші діагностичні програми та застосунки в телефоні.
