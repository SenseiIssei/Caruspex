<!-- en: 210e3d1b -->
# Сборка и тесты

Полное руководство это [CONTRIBUTING.md](../../CONTRIBUTING.md). Эта страница поможет начать.

## Что понадобится

- Rust {{rust}} или новее с `rustfmt` и `clippy`
- Node 26 с npm
- Python 3.12 для инструментов (только стандартная библиотека); в Windows пишите `py -I` вместо `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: среда WebView2, в Windows 10 и 11 она уже есть

## Первая сборка

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Интерфейс встраивается в приложение, поэтому собирайте его перед первой командой `cargo` и после изменений в `app/src`.

## Во время работы

| Команда | Что вы получите |
|---|---|
| `npm --prefix app run dev:app` | приложение с мгновенной перезагрузкой |
| `npm --prefix app run dev` | только интерфейс в браузере по адресу `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | инструмент командной строки с демо-автомобилем |
| `python tools/mock_elm327.py --can` | имитированный адаптер по адресу `127.0.0.1:35000` |

Для тестов используйте отдельный гараж, чтобы ваш оставался чистым: задайте в `CARUSPEX_GARAGE` файл или в `CARUSPEX_PROFILE_DIR`
папку.

## Тесты

Ни одному тесту не нужны машина или адаптер.

```bash
cargo test --workspace
npm --prefix app test
```

Всё, что должен пройти pull request, запускается одной командой, без интернета:

```bash
bash tools/check_all.sh
```

После ошибки проверка идёт дальше и в конце перечисляет все ошибки. CI выполняет то же самое в Windows, Linux и macOS и собирает
пакеты.

## Ваш pull request

1. Одно исправление или одна функция, в ветку `main`.
2. Напишите, что изменено, почему и как вы это проверяли: демо-автомобиль, запись или настоящая машина.
3. Соблюдайте [стиль кода и правила безопасности](Code-style-and-safety-rules.md).
4. Ваш вклад публикуется под лицензией MIT.
