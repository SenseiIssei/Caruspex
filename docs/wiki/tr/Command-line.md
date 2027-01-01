<!-- en: cfdd6d38 -->
# Komut satırı

`caruspex_cli`, uygulamanın pencereyle yaptığını pencere olmadan yapar: betikler, sunucular ve terminali sevenler için.
Windows yükleyicisiyle birlikte gelir; Windows, Linux ve macOS için ayrı bir arşiv olarak da bulunur.

## İlk örnekler

```bash
# Araç olmadan
caruspex_cli read --demo

# Portu bulun, sonra arızaları ve hazır olma durumunu okuyun
caruspex_cli ports
caruspex_cli read --port COM5

# Bir Wi-Fi adaptörü ve ağ kablolu bir BMW
caruspex_cli read --tcp 192.168.0.10
caruspex_cli ecus --enet auto

# Almanca PDF raporu
caruspex_cli report --port COM5 --lang de report.pdf
```

Linux'ta port `/dev/ttyUSB0`, macOS'ta `/dev/cu.usbserial-...` adını taşır.

## Daha fazla örnek

```bash
# CSV olarak canlı değerler: motor devri, araç hızı ve soğutma suyu, bir dakika boyunca saniyede iki kez
caruspex_cli log --port COM5 --pids 0C,0D,05 --every 500 --seconds 60 drive.csv

# Diğer programlar için
caruspex_cli read --port COM5 --json

# KKL kablosunu araç olmadan test edin, sonra eski bir Volkswagen'i tarayın
caruspex_cli kklcheck --port COM3
caruspex_cli kkl --port COM3
caruspex_cli kkl --port COM3 --address 01 --groups 1,2,3

# Bir modelin üretici değerleri
caruspex_cli custom --pack "obdb:toyota prius 2018"

# Bir oturumu kaydedin ve sonra oynatın
caruspex_cli read --port COM5 --record session.jsonl
caruspex_cli read --replay session.jsonl

# Bir kaydı demo için bir araca dönüştürün
caruspex_cli pack-from-recording session.jsonl -o mycar.json
caruspex_cli read --demo-pack mycar.json

# Bir sorun raporu veya içinde rapor bulunan bir issue metni
caruspex_cli read-report issue.txt
caruspex_cli read-report issue.txt -o case.jsonl

# Bir kamyon
caruspex_cli j1939 --port COM5
```

## Tüm komutlar ve seçenekler

Bu, `caruspex_cli help` komutunun çıktısıdır:

```text
{{cli-usage}}
```

## Bilmekte fayda var

- `clear` ve `j1939 --clear`, arıza belleğini ancak `y` yanıtını verdikten sonra siler. `--yes` bu soruyu atlar, betikler içindir. Önce
  [silmenin ne yaptığını](Faults-and-what-to-do.md#clearing-faults) okuyun. Diğer tüm komutlar yalnızca okur;
  `mcp` ile silmeye önce izin verilmesi gerekir.
- `caruspex_cli mcp`, [yapay zekâ programları](AI-programs.md) içindir. Terminalde yalnızca bekler.
- `ecus --json`, `status` ve `misfires` okunamadığında bunlar için bir gerekçeyle birlikte `null` verir.
- `-v` VIN'i, seri numaralarını ve adresleri gizler, böylece satırlarını paylaşabilirsiniz. `--include-vin` ile her şeyi gösterir.
- `log` var olan bir dosyanın üzerine asla yazmaz.
- Standart çıktıya `--json` veya CSV yazılırken `-v` satırları hata çıktısına gider.
- `--did` için `--ids`, `--groups` için `--address` gerekir.

## Çıkış kodları

| Kod | Anlamı |
|---|---|
| 0 | her şey yolunda |
| 1 | yanlış komut veya seçenek, ya da `log` dosyası zaten var |
| 2 | port veya bağlantı açılamadı |
| 3 | adaptör veya kontrol ünitesi yanıt vermiyor ya da tarama her üniteye soru soramadı |
| 4 | araç bu soruya yanıt vermedi |
| 5 | `log` bağlantı koptuğu için bitti ya da rapor yazılamadı |

## Uygulamanın seçenekleri

Uygulamanın da seçenekleri vardır. `caruspex --help` hepsini listeler.

| Seçenek | Ne yapar |
|---|---|
| `--demo` | demo araca bağlan |
| `--port <port\|auto>`, `--tcp <host:port>`, `--bluetooth <address\|auto>`, `--enet <address\|auto>`, `--can <spec>` | açılışta bağlan |
| `--replay <file.jsonl>` | bir kaydı oynat |
| `--report <file>` | bağlandıktan sonra rapor yaz, sonra çık |
| `--page <name>` | bu sayfayı aç, örneğin `faults` veya `live` |
| `--mode <beginner\|pro>`, `--language <code>`, `--theme <dark\|light>` | yalnızca bu çalıştırma için |
| `--shot <file.png>`, `--size <WxH>` | pencerenin görüntüsünü kaydet, sonra çık |
