<!-- en: 5168727b -->
# Kendaraan dan cakupan

## Jawaban singkatnya

- **Data mesin dan kesalahan** jalan di semua mobil dengan OBD-II atau EOBD: di AS sejak 1996, di Eropa bensin sejak 2001 dan
  diesel sejak 2004. Untuk negara lain, lihat [Jepang, Tiongkok, dan Korea](#japan-china-and-korea).
- **Semua unit kontrol** tergantung merek dan tahun, lihat [Unit kontrol](Control-units.md#which-way-reaches-what).
- **Mobil lama** grup VW sejak sekitar 1990 bisa dengan kabel KKL.
- **Sepeda motor** mulai Euro 5 bisa dengan kabel adaptor untuk colokannya, **truk dan bus** lewat SAE J1939.
- Mobil tanpa soket diagnosis juga ada di katalog, dan Caruspex memberi tahu bahwa tidak ada yang bisa disambungkan.

Halaman **Kendaraan** dalam mode profesional memberi tahu untuk tiap model soket apa yang dimilikinya, di mana letaknya, dan cara mana yang jalan. Ia juga
memeriksa VIN.

<img src="../screenshot-vehicles.png" alt="Katalog kendaraan" width="800">

## Jepang, Tiongkok, dan Korea

| Dibuat untuk | Diagnosis standar untuk data mesin dan kesalahan |
|---|---|
| Jepang | Model baru sejak Oktober 2008, model lama yang masih diproduksi dan mobil impor sejak September 2010. Di sana namanya J-OBD II dan memakai soket serta protokol yang sama. |
| Tiongkok | Wajib sejak 2008, untuk semua mobil bensin yang dijual sejak pertengahan 2009. |
| Korea | Mobil bensin bertahap sejak 2005 dan semuanya sejak 2007, sesuai rencana kementerian lingkungan hidup pada 2004. |

- **Mobil yang lebih tua** bisa saja punya soket yang sama tetapi tetap tidak menjawab. Mencoba tidak ada ruginya: membaca tidak mengubah apa pun di mobil.
- **Mobil yang dibuat untuk Jepang** punya nomor rangka seperti `NHP10-1234567`, bukan VIN 17 karakter. Pemeriksaan VIN di halaman
  **Kendaraan** mengenali banyak di antaranya dan menyebutkan merek serta model. Tahun model tidak ada di nomor itu.
- **Mobil listrik** tidak wajib memberikan nilai standar. Apa yang bisa dipakai pada mobil listrik ada di
  [Baterai dan mobil listrik](Battery-and-electric-cars.md).
- **Uji kendaraan resmi** memakai alatnya sendiri, di Jepang sejak Oktober 2024 juga lewat soket ini. Caruspex tidak menggantikannya.
  [Pemeriksaan kesehatan](Health-check.md) menunjukkan lebih dulu apakah ada kesalahan tersimpan. Cabut adaptormu sebelum uji.
- Sejauh ini belum ada yang melaporkan uji dengan mobil yang dibuat untuk salah satu negara ini.
  [Laporan ujimu](Tested-cars.md#add-your-car) akan jadi yang pertama.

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

[docs/coverage.md](../coverage.md) adalah daftar berbahasa Inggris untuk para pengelola yang ditulis sendiri oleh `tools/coverage.py`. Daftar itu menunjukkan untuk
berapa bagian dari semua generasi sesuatu tersedia: model dari VIN, dimensi, kode mesin, nilai pabrikan, unit
kontrol, kode pabrikan, dan soket. Kolom *berbobot* menghitung tiap generasi sesering ia ada di jalan, jadi mobil
yang umum lebih berpengaruh daripada yang langka. Di bawahnya ada daftar kekurangan, yang paling berguna dulu.

## Ada yang kurang atau salah?

Beri tahu saya lewat [laporan](Reporting-a-problem.md), atau tambahkan sendiri:
[Menambah data dan adaptor](Adding-data-and-adapters.md).
