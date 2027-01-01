<!-- en: cfdd6d38 -->
# Командний рядок

`caruspex_cli` робить без вікна те, що застосунок робить із вікном: для скриптів, серверів і тих, кому подобається термінал.
Він постачається з інсталятором для Windows та окремим архівом для Windows, Linux і macOS.

## Перші приклади

```bash
# Без авто
caruspex_cli read --demo

# Знайти порт, потім зчитати несправності та готовність
caruspex_cli ports
caruspex_cli read --port COM5

# Адаптер Wi-Fi та BMW з мережевим кабелем
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Звіт у PDF німецькою
caruspex_cli report --port COM5 --lang de report.pdf
```

На Linux порт називається `/dev/ttyUSB0`, на macOS `/dev/cu.usbserial-...`.

## Ще приклади

```bash
# Поточні значення в CSV: оберти двигуна, швидкість і температура охолоджувальної рідини, двічі на секунду протягом хвилини
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Для інших програм
caruspex_cli read --port COM5 --json

# Перевірити KKL-кабель без авто, потім сканувати старіший Volkswagen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Значення виробника для моделі
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Записати сеанс і відтворити його пізніше
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Зробити із запису авто для демонстрації
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Звіт про проблему або текст звернення, у якому він є
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Вантажівка
caruspex_cli j1939 --port COM5
```

## Усі команди та параметри

Це вивід `caruspex_cli help`:

```text
{{cli-usage}}
```

## Корисно знати

- `clear` та `j1939 --clear` очищають пам'ять несправностей лише після відповіді `y`. `--yes` пропускає запитання, для скриптів. Спершу
  прочитайте, [що дає очищення](Faults-and-what-to-do.md#clearing-faults). Усі інші команди лише читають; у режимі
  `mcp` очищення треба спершу дозволити.
- `caruspex_cli mcp` призначена для [програм ШІ](AI-programs.md). У терміналі вона лише чекає.
- `ecus --json` видає для `status` та `misfires` значення `null` із поясненням причини, якщо їх не вдалося прочитати.
- `-v` приховує VIN, серійні номери й адреси, тож його рядки можна публікувати. З `--include-vin` показується все.
- `log` ніколи не перезаписує наявний файл.
- З `--json` або CSV на стандартному виводі рядки `-v` ідуть у вивід помилок.
- `--did` потребує `--ids`, а `--groups` потребує `--address`.

## Коди завершення

| Код | Значення |
|---|---|
| 0 | усе спрацювало |
| 1 | неправильна команда чи параметр, або файл для `log` уже існує |
| 2 | не вдалося відкрити порт чи з'єднання |
| 3 | адаптер або блок керування не відповідає, або під час сканування не вдалося опитати всі блоки |
| 4 | авто не відповіло на це запитання |
| 5 | `log` завершився через втрату з'єднання або не вдалося записати звіт |

## Параметри застосунку

У самого застосунку теж є параметри. `caruspex --help` виводить їх список.

| Параметр | Що робить |
|---|---|
| `--demo` | підключитися до демо-автомобіля |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | підключитися під час запуску |
| `--replay <file.jsonl>` | відтворити запис |
| `--report <file>` | створити звіт після підключення й вийти |
| `--page <name>` | відкрити цю сторінку, наприклад `faults` або `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | лише для цього запуску |
| `--shot <file.png>`, `--size <WxH>` | зберегти знімок вікна й вийти |
