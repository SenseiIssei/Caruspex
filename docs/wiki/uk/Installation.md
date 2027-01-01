<!-- en: 93ca5945 -->
# Встановлення

Усі версії є на [сторінці випусків](https://github.com/SenseiIssei/Caruspex/releases/latest). Посилання нижче завжди
завантажують найновішу. Завантажуйте Caruspex лише звідти: копії з інших місць можуть бути змінені.

| Система | Файл | Примітки |
|---|---|---|
| Windows 10 та 11 | [Інсталятор](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-windows-x64-setup.exe) | права адміністратора не потрібні |
| macOS 13 і новіші, Apple Silicon | [Образ диска](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-macos.dmg) | версії для Intel немає |
| Linux x86_64 | [AppImage](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-x86_64.AppImage) | працює майже в кожному дистрибутиві |
| Debian, Ubuntu | [Пакет .deb](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-linux-amd64.deb) | |
| Android 8 і новіші | [APK](https://github.com/SenseiIssei/Caruspex/releases/latest/download/Caruspex-android-arm64.apk) | 64-бітний ARM, тобто майже кожен телефон |
| iPhone, iPad | [TestFlight](https://testflight.apple.com/join/R3R5avF2) | тестується через TestFlight, в App Store ще немає |

Пакети для Windows і macOS **не підписані платним сертифікатом**, тому система один раз запитає перед першим запуском. Як
переконатися, що файл справжній, описано на сторінці
[Оновлення та перевірка завантажень](Updates-and-verifying-downloads.md).

Усі пакети беруться з GitHub, а він із материкового Китаю доступний не завжди. Якщо завантаження обривається, спробуйте ще раз
пізніше або через іншу мережу. Офіційної копії більше ніде немає. Якщо файл вам передав хтось інший, перевірте його, перш ніж відкривати.

## Windows

1. Запустіть інсталятор. Він може також додати інструмент командного рядка `caruspex_cli` до шляху пошуку, а середовище
   виконання Microsoft WebView2 встановлює, лише якщо його немає.
2. Якщо SmartScreen каже, що програма невідома, натисніть **Докладніше**, а потім **Усе одно запустити**.

На сторінці випусків є також портативний zip: розпакуйте його та запустіть `caruspex.exe`.

USB-адаптерам потрібен драйвер для чипа всередині. Windows зазвичай знаходить його сама. Якщо COM-порт не з'являється, див.
[Усунення несправностей](Troubleshooting.md#no-port-appears).

## macOS

1. Відкрийте образ диска й перетягніть Caruspex у **Програми**.
2. Перший запуск буде відхилено. Відкрийте **Системні параметри**, **Приватність і безпека** та натисніть унизу
   **Усе одно відкрити**. Це потрібно лише один раз.

## Linux

AppImage треба зробити виконуваним, після чого він запускається і згодом оновлює сам себе:

```bash
chmod +x Caruspex-linux-x86_64.AppImage
./Caruspex-linux-x86_64.AppImage
```

Пакет .deb встановлюється через `apt`:

```bash
sudo apt install ./Caruspex-linux-amd64.deb
```

Послідовні адаптери належать групі `dialout`. Додайте себе один раз, потім вийдіть із системи та ввійдіть знову:

```bash
sudo usermod -aG dialout $USER
```

## Android

Відкрийте APK і один раз дозвольте браузеру встановлювати невідомі застосунки. Android запитує, бо застосунок не з
Google Play. Що працює на телефоні, а що ні, описано на сторінці [Телефони та планшети](Phones-and-tablets.md).

## iPhone та iPad

Застосунок існує й тестується через [TestFlight](https://testflight.apple.com/join/R3R5avF2) від Apple. Його **ще немає в App Store**.
Що він уміє й чого не вміє, описано на сторінці [Телефони та планшети](Phones-and-tablets.md#iphone-and-ipad).

## Лише інструмент командного рядка

`caruspex_cli` постачається з інсталятором для Windows, а також окремим архівом для Windows, Linux і macOS на сторінці
випусків. Див. [Командний рядок](Command-line.md).

## Видалення Caruspex

1. Якщо хочете стерти й свої дані, спершу натисніть **Видалити всі дані** в [налаштуваннях](Settings.md).
2. Windows: **Настройки**, **Програми**. macOS: перетягніть Caruspex із **Програми** в кошик. Linux: видаліть AppImage або
   виконайте `sudo apt remove caruspex`. Телефон: видаліть застосунок, разом з ним видаляться і його дані.

Звіти та записи, які ви зберегли самі, залишаються там, де ви їх зберегли.

## Що йому потрібно під час роботи

У спокої всі процеси разом займають приблизно від 220 до 330 МБ пам'яті, переважно це веб-вікно системи, яке малює інтерфейс.
Сама програма займає менше 10 МБ, а процесор практично простоює. Як це вимірювали, описано в
[docs/performance.md](../performance.md).
