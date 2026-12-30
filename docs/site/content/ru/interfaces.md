# Адаптеры и интерфейсы

Caruspex сам определяет, что подключено и на каком языке говорит автомобиль. Каким бы путём вы ни подключились к машине, работают одни и те же функции: OBD-II, все блоки управления по UDS, прослушивание широковещательных значений, запись и воспроизведение.

| Интерфейс | Примеры | Страница |
|---|---|---|
| ELM327 по USB | дешёвые кабели ELM327, Vgate, Veepeak | [ELM327 по USB](elm327-usb.md) |
| ELM327 по Bluetooth | адаптеры с классическим Bluetooth и Bluetooth LE, vLinker, Vgate iCar Pro | [ELM327 по Bluetooth](elm327-bluetooth.md) |
| ELM327 по Wi-Fi | адаптеры, которые открывают свою сеть Wi-Fi | [ELM327 по Wi-Fi](elm327-wifi.md) |
| Чипы STN | OBDLink SX, EX, MX+, CX | [OBDLink и STN](obdlink-stn.md) |
| KKL-кабель (VAG 409.1) | кабели на FTDI или CP2102 | [KKL-кабель](kkl.md) |
| Кабель K+DCAN | кабели для BMW с переключателем | [Кабель K+DCAN](kdcan.md) |
| ENET-кабель | BMW и Mini начиная с серии F | [BMW ENET](enet.md) |
| SAE J2534 PassThru | Tactrix OpenPort 2.0, Mongoose, VCX Nano, Scanmatik | [J2534](j2534.md) |
| Адаптер OpenDIAG | открытая плата на ESP32-S3: ELM327 по USB и Bluetooth LE, J2534 | [OpenDIAG](elm327-usb.md#opendiag) |
| SLCAN / Lawicel | CANable, USBtin, CANUSB | [SLCAN](slcan.md) |
| candleLight (Windows, macOS) | CANable, CANtact | [candleLight](slcan.md) |
| GVRET | Macchina M2, Macchina A0, ESP32RET | [GVRET](slcan.md) |
| SocketCAN (Linux) | PEAK, Kvaser, CANable с candleLight, CAN-платы для Raspberry Pi | [SocketCAN](socketcan.md) |
| PEAK PCAN (Windows) | PCAN-USB, PCAN-USB FD | [PCAN](pcan.md) |
| Kvaser (Windows) | Kvaser Leaf, U100 | [Kvaser](kvaser.md) |
| DoIP-кабель | многие автомобили примерно с 2016 года | [DoIP](doip.md) |

## Что умеет каждый из них?

Простого ELM327 хватает для двигателя, коробки передач и, на большинстве машин примерно с 2008 года, всех остальных блоков управления по UDS. Он не умеет старый протокол концерна Volkswagen KWP1281, который подтверждает каждый отдельный байт: для VW, Audi, Seat и Skoda примерно до 2004 года нужен KKL-кабель.

Прямые CAN-интерфейсы (J2534, SLCAN, SocketCAN, PCAN, Kvaser) отдают Caruspex голые CAN-кадры. Транспортный протокол он тогда ведёт сам, что позволяет быстро искать блоки управления параллельно и работать с VW TP 2.0 на машинах концерна Volkswagen примерно с 2004 по 2012 год.

![Проверка адаптера](screenshot-adapter.png)

## Мой адаптер настоящий?

**Тест адаптера** проверяет адаптер командами каждой версии ELM327, измеряет время ответа и честно говорит, что из этого следует: многие дешёвые адаптеры заявляют версию 1.5 или 2.1, но знают только команды версии 1.0. Caruspex никогда ничего не записывает в адаптер.

{{tested}}
