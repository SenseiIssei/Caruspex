# Caruspex на iPhone и iPad

Приложение бесплатное и проходит проверку через TestFlight от Apple. В App Store его пока нет.

[Присоединиться в TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Как установить

1. Установите [TestFlight](https://apps.apple.com/app/testflight/id899247664), бесплатное приложение Apple. Для Caruspex нужна iOS 15 или новее.
2. Откройте [приглашение](https://testflight.apple.com/join/R3R5avF2) на том же устройстве и установите Caruspex оттуда.
3. Запустите Caruspex. Встроенный демо-автомобиль работает без адаптера.

Новые версии приходят через TestFlight. Каждая тестовая версия работает 90 дней.

## Какие адаптеры подходят

| Работает | Не работает |
|---|---|
| Bluetooth LE, например Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Классический Bluetooth: дешёвые адаптеры с PIN-кодом, OBDLink LX |
| Адаптеры Wi-Fi | Кабели USB, KKL и сетевые |
| OBDLink MX+, с настоящим ещё не проверено, см. ниже | |

iOS один раз спросит про Bluetooth и один раз про локальную сеть. В зависимости от адаптера Caruspex нужно одно из двух.

Не создавайте пару с адаптером в настройках iOS, Caruspex найдёт его сам. Сопряжения требуют только OBDLink CX и WiCAN.

Исключение: **OBDLink MX+**. Сначала выполните сопряжение с ним в настройках iPhone в разделе Bluetooth, затем ищите его в Caruspex. Версия из TestFlight может с ним работать, но с настоящим MX+ это ещё никто не проверял. Форки и самостоятельно собранные версии использовать его не могут, для этого нужно самому обратиться в OBDLink.

Пока приложение на iPhone подключалось к одной настоящей машине, по Bluetooth LE. [Отчёт о проверке](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) поможет всем, даже если что-то не работает.
