<!-- en: 210e3d1b -->
# Збірка та тестування

Повний посібник: [CONTRIBUTING.md](../../CONTRIBUTING.md). Ця сторінка допоможе почати.

## Що потрібно

- Rust {{rust}} або новіший з `rustfmt` та `clippy`
- Node 26 з npm
- Python 3.12 для інструментів (лише стандартна бібліотека); на Windows пишіть `py -I` замість `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: середовище виконання WebView2, яке є у Windows 10 та 11

## Перша збірка

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Інтерфейс вбудовується в застосунок, тому збирайте його перед першою командою `cargo` і після змін у `app/src`.

## Під час роботи

| Команда | Що ви отримаєте |
|---|---|
| `npm --prefix app run dev:app` | застосунок із гарячим перезавантаженням |
| `npm --prefix app run dev` | лише інтерфейс у браузері за адресою `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | інструмент командного рядка з демо-автомобілем |
| `python tools/mock_elm327.py --can` | імітований адаптер на `127.0.0.1:35000` |

Для тестів використовуйте окремий гараж, щоб ваш залишався чистим: задайте в `CARUSPEX_GARAGE` файл або в `CARUSPEX_PROFILE_DIR`
теку.

## Тести

Жоден тест не потребує авто чи адаптера.

```bash
cargo test --workspace
npm --prefix app test
```

Усе, що має пройти pull request, запускається однією командою, без інтернету:

```bash
bash tools/check_all.sh
```

Після помилки виконання триває, і в кінці виводиться список усіх помилок. CI запускає те саме на Windows, Linux та macOS і
збирає пакети.

## Ваш pull request

1. Одне виправлення або одна функція, проти `main`.
2. Напишіть, що змінилося, чому і як ви це перевіряли: демо-автомобіль, запис чи справжнє авто.
3. Дотримуйтесь [стилю коду та правил безпеки](Code-style-and-safety-rules.md).
4. Ваш внесок публікується під ліцензією MIT.
