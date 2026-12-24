<!-- en: dc3e4280 -->
# Menambah data dan adaptor

Versi singkat dari perubahan yang paling sering. Versi panjangnya ada di
[CONTRIBUTING.md](../../CONTRIBUTING.md#common-changes-step-by-step). Belum ada kode? Sebuah
[laporan](Reporting-a-problem.md) yang menyebut sumbernya juga sudah membantu.

## Kendaraan

1. Tambahkan satu baris ke berkas yang sesuai di `data/vehicles/`, satu per generasi model, dengan sumbernya di kolom terakhir. Merek
   baru dimasukkan dulu ke `brands.csv`.
2. Kalau kamu tahu letak persis soketnya, tambahkan ke `data/obd_sockets.csv`.
3. Jalankan generator dan tesnya:

```bash
python tools/gen_vehicles.py
python tools/gen_shapes.py
python app/scripts/extract-catalog.py
cargo test -p caruspex-vehicles
```

## Kode kesalahan

1. Kode generik ada di `tools/dtc/generic.py` dan `extended.csv`, kode pabrikan di `brand_codes.csv` dan `brands.py`.
2. Sebutkan sumbernya. Sebuah kode dihitung *terkonfirmasi* bila ada dua sumber independen, selain itu *tunggal*, dan aplikasi menyatakannya.
3. Jalankan `python tools/gen_dtc.py`. Teks baru memerlukan semua bahasa, lihat [Terjemahan](Translations.md).

## Unit kontrol

Tambahkan satu baris ke berkas merek tersebut di `data/ecus/` berisi alamat, nama dalam bahasa Jerman dan Inggris, serta sumbernya. Jalankan
`python tools/gen_ecus.py`. Kalau bertanya ke unit itu bisa memicu alarm mobil, tandai di kolom `alarm`.

## Nilai pabrikan

Sebuah CSV di `data/pids/` dalam format aplikasi Torque dengan beberapa kolom tambahan. Setiap nilai menyebut sumbernya. Jalankan
`python tools/gen_pids.py`, lalu coba paketnya pada sebuah rekaman:

```bash
cargo run -p caruspex-cli -- custom --replay session.jsonl --pack <id>
```

Nilai di `data/obdb/` dan `data/opendbc/` berasal dari proyek lain. Perbaiki di sana.

## Adaptor

1. Cara baru menuju ELM327 mengimplementasikan `Transport` di `caruspex-link`. Kabel K-line mengimplementasikan `ByteStream`. Antarmuka
   jaringan atau CAN masuk ke `caruspex-net` dan berujung pada sesuatu yang menjawab seperti ELM327.
2. Uji dengan tiruan perangkatnya.
3. Tambahkan sebuah job di worker, sebuah perintah, dan pilihannya di halaman Hubungkan.
4. Dokumentasikan di situs web dan di wiki ini, lalu tambahkan ke formulir laporan uji.

## Mobil yang sudah diuji

Satu entri di `data/tested.json` dengan nomor laporan publiknya. Lalu jalankan `python tools/readme_languages.py`.
