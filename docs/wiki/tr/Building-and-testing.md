<!-- en: 210e3d1b -->
# Derleme ve test

Tam rehber [CONTRIBUTING.md](../../CONTRIBUTING.md) dosyasıdır. Bu sayfa başlamanızı sağlar.

## Neler gerekir

- `rustfmt` ve `clippy` ile Rust {{rust}} veya daha yenisi
- npm ile Node 26
- Araçlar için Python 3.12 (yalnızca standart kütüphane); Windows'ta `python` yerine `py -I` yazın
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: Windows 10 ve 11'de bulunan WebView2 çalışma zamanı

## İlk derleme

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Arayüz uygulamaya gömülür; bu yüzden ilk `cargo` komutundan önce ve `app/src` içindeki değişikliklerden sonra derleyin.

## Çalışırken

| Komut | Ne elde edersiniz |
|---|---|
| `npm --prefix app run dev:app` | canlı yenilemeli uygulama |
| `npm --prefix app run dev` | yalnızca tarayıcıda arayüz, `http://localhost:5287/?demo` adresinde |
| `cargo run -p caruspex-cli -- read --demo` | demo araçla komut satırı aracı |
| `python tools/mock_elm327.py --can` | `127.0.0.1:35000` adresinde simüle bir adaptör |

Testler için ayrı bir garaj kullanın, sizinki temiz kalsın: `CARUSPEX_GARAGE` değişkenini bir dosyaya veya
`CARUSPEX_PROFILE_DIR` değişkenini bir klasöre ayarlayın.

## Testler

Hiçbir test araç veya adaptör gerektirmez.

```bash
cargo test --workspace
npm --prefix app test
```

Bir pull request'in geçmesi gereken her şey tek komutla, çevrimdışı çalışır:

```bash
bash tools/check_all.sh
```

Bir hatadan sonra devam eder ve sonunda hepsini listeler. CI aynısını Windows, Linux ve macOS'ta çalıştırır ve paketleri
derler.

## Pull request'iniz

1. `main` dalına karşı tek bir düzeltme veya tek bir özellik.
2. Neyin, neden değiştiğini ve nasıl test ettiğinizi yazın: demo araç, kayıt veya gerçek araç.
3. [Kod stili ve güvenlik kurallarına](Code-style-and-safety-rules.md) uyun.
4. Katkınız MIT lisansı altında yayımlanır.
