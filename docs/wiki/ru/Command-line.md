<!-- en: cfdd6d38 -->
# Командная строка

`caruspex_cli` делает без окна то, что приложение делает с окном: для скриптов, серверов и тех, кто любит терминал. Он
входит в установщик для Windows и поставляется отдельным архивом для Windows, Linux и macOS.

## Первые примеры

```bash
# Без машины
caruspex_cli read --demo

# Найти порт, затем прочитать неисправности и мониторы готовности
caruspex_cli ports
caruspex_cli read --port COM5

# Wi-Fi-адаптер и BMW с сетевым кабелем
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Отчёт в PDF на немецком
caruspex_cli report --port COM5 --lang de report.pdf
```

В Linux порт называется `/dev/ttyUSB0`, в macOS `/dev/cu.usbserial-...`.

## Ещё примеры

```bash
# Текущие значения в CSV: обороты двигателя, скорость и охлаждающая жидкость, дважды в секунду в течение минуты
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Для других программ
caruspex_cli read --port COM5 --json

# Проверить KKL-кабель без машины, затем просканировать старый Volkswagen
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Значения производителя для модели
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Записать сеанс и воспроизвести позже
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Сделать из записи машину для демонстрации
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Отчёт о проблеме или текст обращения, в котором он есть
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Грузовик
caruspex_cli j1939 --port COM5
```

## Все команды и параметры

Это вывод команды `caruspex_cli help`:

```text
{{cli-usage}}
```

## Полезно знать

- `clear` и `j1939 --clear` стирают память неисправностей **без запроса подтверждения**, потому что сама команда уже и есть решение. Сначала прочитайте,
  [что делает стирание](Faults-and-what-to-do.md#clearing-faults). Все остальные команды только читают; в режиме
  `mcp` стирание нужно сначала разрешить.
- `caruspex_cli mcp` предназначена для [программ ИИ](AI-programs.md). В терминале она просто ждёт.
- `ecus --json` выдаёт для `status` и `misfires` значение `null` с указанием причины, если их не удалось прочитать.
- `-v` скрывает VIN, серийные номера и адреса, поэтому его строки можно публиковать. С `--include-vin` показывается всё.
- `log` никогда не перезаписывает существующий файл.
- При `--json` или CSV в стандартном выводе строки от `-v` идут в поток ошибок.
- Для `--did` нужен `--ids`, а для `--groups` нужен `--address`.

## Коды завершения

| Код | Значение |
|---|---|
| 0 | всё сработало |
| 1 | неверная команда или параметр, или файл для `log` уже существует |
| 2 | не удалось открыть порт или соединение |
| 3 | адаптер или блок управления не отвечает, или при сканировании удалось опросить не все блоки |
| 4 | машина не дала ответа на этот вопрос |
| 5 | `log` завершился из-за потери соединения, или не удалось записать отчёт |

## Параметры приложения

У самого приложения тоже есть параметры. Их список выводит `caruspex --help`.

| Параметр | Что делает |
|---|---|
| `--demo` | подключиться к демо-автомобилю |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | подключиться при запуске |
| `--replay <file.jsonl>` | воспроизвести запись |
| `--report <file>` | после подключения записать отчёт и завершиться |
| `--page <name>` | открыть эту страницу, например `faults` или `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | только для этого запуска |
| `--shot <file.png>`, `--size <WxH>` | сохранить снимок окна и завершиться |
