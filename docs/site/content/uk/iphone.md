# Caruspex на iPhone та iPad

Застосунок безкоштовний і перевіряється через TestFlight від Apple. В App Store його поки немає.

[Приєднатися в TestFlight](https://testflight.apple.com/join/R3R5avF2)

## Як установити

1. Установіть [TestFlight](https://apps.apple.com/app/testflight/id899247664), безкоштовний застосунок Apple. Для Caruspex потрібна iOS 15 або новіша.
2. Відкрийте [запрошення](https://testflight.apple.com/join/R3R5avF2) на тому самому пристрої та встановіть Caruspex звідти.
3. Запустіть Caruspex. Вбудоване демо-авто працює без адаптера.

Нові версії надходять через TestFlight. Кожна тестова версія працює 90 днів.

## Які адаптери підходять

| Працює | Не працює |
|---|---|
| Bluetooth LE, наприклад Vgate iCar Pro BLE, OBDLink CX, Veepeak BLE | Класичний Bluetooth: дешеві адаптери з PIN-кодом, OBDLink LX |
| Адаптери Wi-Fi | Кабелі USB, KKL та мережеві |
| OBDLink MX+, зі справжнім ще не перевірено, див. нижче | |

iOS один раз запитає про Bluetooth і один раз про локальну мережу. Залежно від адаптера Caruspex потрібне одне з двох.

Не створюйте пару з адаптером у налаштуваннях iOS, Caruspex знайде його сам. Сполучення просять лише OBDLink CX і WiCAN.

Виняток: **OBDLink MX+**. Спочатку створіть з ним пару в налаштуваннях iPhone у розділі Bluetooth, потім шукайте його в Caruspex. Версія з TestFlight може з ним працювати, але зі справжнім MX+ цього ще ніхто не перевіряв. Форки та самостійно зібрані версії використовувати його не можуть, для цього треба самому звернутися до OBDLink.

Поки що застосунок на iPhone підключався до одного справжнього авто, через Bluetooth LE. [Звіт про перевірку](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) допоможе всім, навіть якщо щось не працює.
