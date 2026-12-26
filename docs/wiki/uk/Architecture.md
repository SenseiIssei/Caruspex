<!-- en: 07b6c315 -->
# Архітектура

Caruspex - це один робочий простір Cargo на Rust із застосунком Tauri зверху. Інтерфейс написано на React і TypeScript у
веб-вікні системи. Повна карта є в [docs/ARCHITECTURE.md](../ARCHITECTURE.md), а тут огляд.

```mermaid
flowchart LR
  page["Page<br/>app/src"] -- command --> tauri["Tauri command"]
  tauri -- job --> worker["Worker thread"]
  worker --> protocol["Protocol"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Car"]
  worker -- events --> page
```

## Ідея

- **З'єднанням володіє один потік.** Worker виконує завдання одне за одним. Інтерфейс ніколи не чекає на авто.
- **Усе виглядає як ELM327.** Мережеві кабелі, CAN-інтерфейси, демо-автомобіль і записи завершуються чимось, що відповідає
  як ELM327. Протоколам зверху байдуже, що знаходиться знизу.
- **Авто не потрібне.** Демо-автомобіль і записи є звичайними транспортами, тому всі тести виконуються без обладнання.

## Крейти

| Крейт | Що в ньому |
|---|---|
| `caruspex-link` | шляхи до адаптера: послідовний порт, TCP, Bluetooth, K-лінія, драйвер ELM327 |
| `caruspex-net` | ENET, DoIP та сирі CAN-інтерфейси з власним транспортним протоколом |
| `caruspex-j2534` | драйвери J2534 і допоміжна програма для 32-бітних |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, K-лінія BMW, J1939 |
| `caruspex-data` | коди несправностей, PID, адреси блоків керування |
| `caruspex-vehicles` | VIN, каталог авто, роз'єми, габарити, відкликання |
| `caruspex-record` | записи, відтворення, пакети значень виробника, звіти про проблеми |
| `caruspex-analysis`, `caruspex-advice` | перевірка стану, перевірка вживаного авто, тест батареї; що робити |
| `caruspex-demo` | демо-легковик і вантажівка |
| `caruspex-tune` | симулятор тюнінгу без жодного доступу до авто |
| `caruspex-pdf` | маленький генератор PDF |
| `caruspex-i18n` | 19 мов |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | інструмент командного рядка, пошук кодів, браузерна версія |
| `app/src-tauri` | застосунок: вікно, worker, налаштування, гараж, оновлення |

Правила коду на Rust описані в [crates/README.md](../../crates/README.md).

## Шлях одного натискання

«Зчитати пам'ять несправностей» іде з `FaultsPage.tsx` через команду `read_faults` у `commands.rs` як завдання до worker,
звідти через `caruspex_protocols::Obd2` і драйвер ELM327 до адаптера. Відповідь повертається як подія `faults`.
Кожна команда й подія оголошені в `app/src/api/contract.ts`. У звичайному браузері місце Rust займає імітований
бекенд.

## Маленький і швидкий

Виміряні числа, бенчмарк і захисні тести описані в [docs/performance.md](../performance.md).
