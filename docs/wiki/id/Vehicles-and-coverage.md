<!-- en: 13f59ccb -->
# Kendaraan dan cakupan

## Jawaban singkatnya

- **Data mesin dan kesalahan** jalan di semua mobil dengan OBD-II atau EOBD: di AS sejak 1996, di Eropa bensin sejak 2001 dan
  diesel sejak 2004.
- **Semua unit kontrol** tergantung merek dan tahun, lihat [Unit kontrol](Control-units.md#which-way-reaches-what).
- **Mobil lama** grup VW sejak sekitar 1990 bisa dengan kabel KKL.
- **Sepeda motor** mulai Euro 5 bisa dengan kabel adaptor untuk colokannya, **truk dan bus** lewat SAE J1939.
- Mobil tanpa soket diagnosis juga ada di katalog, dan Caruspex memberi tahu bahwa tidak ada yang bisa disambungkan.

Halaman **Kendaraan** dalam mode profesional memberi tahu untuk tiap model soket apa yang dimilikinya, di mana letaknya, dan cara mana yang jalan. Ia juga
memeriksa VIN.

<img src="../screenshot-vehicles.png" alt="Katalog kendaraan" width="800">

## Dalam angka

| Apa | Berapa |
|---|---:|
| Merek | {{brands}} |
| Generasi model | {{generations}} |
| Generasi dengan letak soket yang persis | {{sockets}} |
| Unit kontrol yang dikenal namanya | {{units}} |
| Keluarga merek dari unit kontrol ini | {{unit-families}} |

Angkanya dihitung dari kode sumber saat ini, jadi bisa sedikit lebih maju daripada rilis terbaru.

## Ada di katalog tidak sama dengan sudah diuji

| Tingkat | Artinya |
|---|---|
| Ada di katalog | Caruspex mengenal modelnya, soketnya, dan protokolnya. |
| Data tersedia | Ada alamat unit kontrol, kode pabrikan, atau nilai pabrikan untuknya, dari sumber bebas. |
| Sudah diuji | Seseorang mencoba Caruspex di mobil ini dan melaporkannya, lihat [Mobil yang sudah diuji](Tested-cars.md). |

Banyak datanya berasal dari Amerika Serikat. Sebuah pabrikan bisa memakai kode secara berbeda pada mobil untuk pasar lain.

## Membaca daftar cakupan

[docs/coverage.md](../coverage.md) adalah daftar berbahasa Jerman untuk para pengelola yang ditulis sendiri oleh `tools/coverage.py`. Daftar itu menunjukkan untuk
berapa bagian dari semua generasi sesuatu tersedia: model dari VIN, dimensi, kode mesin, nilai pabrikan, unit
kontrol, kode pabrikan, dan soket. Kolom *berbobot* menghitung tiap generasi sesering ia ada di jalan, jadi mobil
yang umum lebih berpengaruh daripada yang langka. Di bawahnya ada daftar kekurangan, yang paling berguna dulu.

## Ada yang kurang atau salah?

Beri tahu saya lewat [laporan](Reporting-a-problem.md), atau tambahkan sendiri:
[Menambah data dan adaptor](Adding-data-and-adapters.md).
