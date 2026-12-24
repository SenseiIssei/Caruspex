<!-- en: 210e3d1b -->
# Membangun dan menguji

Panduan lengkapnya ada di [CONTRIBUTING.md](../../CONTRIBUTING.md). Halaman ini untuk memulai.

## Yang kamu butuhkan

- Rust {{rust}} atau lebih baru dengan `rustfmt` dan `clippy`
- Node 26 dengan npm
- Python 3.12 untuk alat bantunya (hanya pustaka standar); di Windows tulis `py -I` sebagai ganti `python`
- Linux: `sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev libdbus-1-dev libudev-dev pkg-config`
- Windows: runtime WebView2, yang sudah ada di Windows 10 dan 11

## Build pertama

```bash
git clone https://github.com/SenseiIssei/Caruspex.git
cd Caruspex
npm --prefix app ci
npm --prefix app run build
cargo run -p caruspex-app -- --demo
```

Antarmukanya dibangun ke dalam aplikasi, jadi bangun dulu sebelum perintah `cargo` pertama dan setiap kali ada perubahan di `app/src`.

## Selama mengerjakan

| Perintah | Yang kamu dapat |
|---|---|
| `npm --prefix app run dev:app` | aplikasi dengan muat ulang langsung |
| `npm --prefix app run dev` | hanya antarmukanya di peramban, di `http://localhost:5287/?demo` |
| `cargo run -p caruspex-cli -- read --demo` | alat baris perintah dengan mobil demo |
| `python tools/mock_elm327.py --can` | adaptor simulasi di `127.0.0.1:35000` |

Pakai garasi tersendiri untuk tes, supaya garasimu tetap bersih: atur `CARUSPEX_GARAGE` ke sebuah berkas atau `CARUSPEX_PROFILE_DIR` ke sebuah
folder.

## Tes

Tidak ada tes yang memerlukan mobil atau adaptor.

```bash
cargo test --workspace
npm --prefix app test
```

Semua yang harus dilewati sebuah pull request bisa dijalankan dengan satu perintah, secara offline:

```bash
bash tools/check_all.sh
```

Ia tetap lanjut setelah ada kegagalan dan mendaftar semuanya di akhir. CI menjalankan hal yang sama di Windows, Linux, dan macOS serta membangun
paketnya.

## Pull request kamu

1. Satu perbaikan atau satu fitur, terhadap `main`.
2. Jelaskan apa yang berubah, mengapa, dan bagaimana kamu mengujinya: mobil demo, rekaman, atau mobil asli.
3. Ikuti [gaya kode dan aturan keselamatan](Code-style-and-safety-rules.md).
4. Kontribusimu diterbitkan di bawah lisensi MIT.
