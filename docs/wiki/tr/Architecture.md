<!-- en: db23fa71 -->
# Mimari

Caruspex, üzerinde bir Tauri uygulaması bulunan, Rust ile yazılmış tek bir Cargo çalışma alanıdır. Arayüz, sistemin web
görünümünde React ve TypeScript ile yazılmıştır. Tam harita [docs/ARCHITECTURE.md](../ARCHITECTURE.md) dosyasındadır, bu
genel bir bakıştır.

```mermaid
flowchart TD
  page["Sayfa<br/>app/src"] -- komut --> tauri["Tauri komutu"]
  tauri -- iş --> worker["İşçi iş parçacığı"]
  worker --> protocol["Protokol"]
  protocol --> transport["Aktarım"]
  transport --> adapter["Adaptör"]
  adapter --> car["Araç"]
  worker -- olaylar --> page
```

## Fikir

- **Bağlantının sahibi tek bir iş parçacığıdır.** İşçi, işleri birbiri ardına yapar. Arayüz aracı asla beklemez.
- **Her şey bir ELM327 gibi görünür.** Ağ kabloları, CAN arayüzleri, demo araç ve kayıtlar, ELM327 gibi yanıt veren bir
  şeye dönüşür. Üstteki protokoller altta ne olduğunu umursamaz.
- **Araç gerekmez.** Demo araç ve kayıtlar sıradan aktarımlardır, bu yüzden tüm testler donanım olmadan çalışır.

## Crate'ler

| Crate | İçinde ne var |
|---|---|
| `caruspex-link` | adaptöre giden yollar: seri, TCP, Bluetooth, K-hattı, ELM327 sürücüsü |
| `caruspex-net` | kendi aktarım protokolüyle ENET, DoIP ve ham CAN arayüzleri |
| `caruspex-j2534` | J2534 sürücüleri ve 32 bit olanlar için yardımcı |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-hattı, J1939 |
| `caruspex-data` | arıza kodları, PID'ler, kontrol ünitesi adresleri |
| `caruspex-vehicles` | VIN, araç kataloğu, soketler, ölçüler, geri çağırmalar |
| `caruspex-record` | kayıtlar, oynatma, üretici değeri paketleri, sorun raporları |
| `caruspex-analysis`, `caruspex-advice` | sağlık kontrolü, ikinci el araç kontrolü, akü testi; ne yapılmalı |
| `caruspex-demo` | demo araç ve kamyon |
| `caruspex-tune` | araca giden hiçbir yolu olmayan tuning simülatörü |
| `caruspex-pdf` | küçük bir PDF yazıcı |
| `caruspex-i18n` | 20 dil |
| `caruspex-mcp`, `caruspex-local` | yapay zekâ programları için sunucu ve onunla açık uygulama arasındaki bağlantı |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | komut satırı aracı, kod arama, tarayıcı sürümü |
| `app/src-tauri` | uygulama: pencere, işçi, ayarlar, garaj, güncelleyici |

Rust kodunun kuralları [crates/README.md](../../crates/README.md) dosyasındadır.

## Tek bir tıklamayı izlemek

"Arıza belleğini oku", `FaultsPage.tsx` dosyasından `commands.rs` içindeki `read_faults` komutuyla bir iş olarak işçiye,
oradan `caruspex_protocols::Obd2` ve ELM327 sürücüsü üzerinden adaptöre gider. Yanıt `faults` olayı olarak geri döner.
Her komut ve olay `app/src/api/contract.ts` içinde tanımlıdır. Düz bir tarayıcıda Rust'ın yerini simüle bir arka uç alır.

## Küçük ve hızlı

Ölçülen sayılar, karşılaştırma testi ve koruma testleri [docs/performance.md](../performance.md) dosyasındadır.
