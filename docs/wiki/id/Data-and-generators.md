<!-- en: bbd42c89 -->
# Data dan generator

Pengetahuan Caruspex tersimpan dalam berkas teks. Skrip Python mengubahnya menjadi tabel Rust, yang dibangun ke dalam program.
**Jangan pernah mengedit berkas di folder `generated`**: ubah sumbernya lalu jalankan generatornya. CI membandingkan keduanya.

| Data | Sumber | Generator |
|---|---|---|
| Kode kesalahan, penyebab, pemeriksaan | `tools/dtc/` | `tools/gen_dtc.py` |
| Kendaraan, letak soket | `data/vehicles/`, `data/obd_sockets.csv` | `tools/gen_vehicles.py` |
| Alamat unit kontrol | `data/ecus/` | `tools/gen_ecus.py` |
| Paket nilai pabrikan | `data/pids/` | `tools/gen_pids.py` |
| Nilai dari OBDb dan opendbc | `data/obdb/`, `data/opendbc/` | `tools/gen_obdb.py`, `tools/gen_opendbc.py` |
| Kode mesin | `data/engines/` | `tools/gen_engines.py` |
| Kode pabrikan dalam VIN | `data/wmi/` | `tools/gen_wmi.py` |
| Dimensi | `data/dimensions_manual.csv`, `data/wikidata/`, `data/rdw/` | `tools/gen_dimensions.py` |
| Nama mobil dalam bahasa Tionghoa, Jepang, dan Korea | `data/names/` | `tools/gen_names.py` |
| Bentuk bodi untuk tampilan 3D | `data/shapes/` | `tools/gen_shapes.py` |
| Penarikan kembali (recall) | lembaga berwenang | `tools/gen_recalls.py` |
| Mobil yang sudah diuji | `data/tested.json` | `tools/readme_languages.py` |

Kolom setiap berkas dijelaskan di bagian atas generatornya.

## Aturan untuk data

- **Setiap baris memerlukan sumber**, dan sumbernya harus bebas: domain publik, CC0, CC BY, CC BY-SA, atau lisensi permisif.
- Tidak ada yang berasal dari perangkat lunak pabrikan, basis data berbayar, standar berbayar, forum, dokumen bocoran, atau proyek GPL.
- Ambil faktanya, bukan kata-katanya. Teksnya milik Caruspex sendiri.
- Data di bawah CC BY-SA disimpan di folder tersendiri beserta lisensinya.
- Rumus yang salah lebih buruk daripada tidak ada. Kalau sumbernya tidak pasti, kosongkan nilainya.

Semua sumber yang pernah diperiksa, termasuk yang tidak bisa dipakai, ada di [docs/code-sources.md](../code-sources.md).

## Jaringan

Generator bekerja secara offline. Hanya yang memakai `--fetch` yang mengunduh dari sumbernya, ke folder `.cache`. Sekali sebulan
sebuah workflow mencari hal baru di sumber-sumber itu dan membuka issue.
