<!-- en: 842b7778 -->
# Caruspex

**Caruspex membaca apa yang disimpan mobilmu dan menjelaskannya dengan bahasa sederhana.** Ini program diagnostik gratis untuk mobil,
sepeda motor, dan truk: colokkan adaptor ke soket diagnosis, sambungkan, lalu lihat kesalahannya, apa artinya, seberapa
mendesak, dan apa yang harus dilakukan berikutnya. Ia berjalan di Windows, Linux, macOS, dan Android, tersedia dalam 18 bahasa, dan bekerja
tanpa akun, tanpa iklan, dan tanpa internet. Aplikasi iPhone sedang dalam pengujian.

Wiki ini menjelaskan versi **{{version}}**.

<img src="../screenshot-overview.png" alt="Halaman awal Caruspex dengan mobil demo" width="800">

## Untuk siapa

- **Pemilik mobil** yang ingin tahu arti sebuah lampu peringatan sebelum pergi ke bengkel.
- **Orang yang membeli mobil bekas** dan ingin melihat di balik memori kesalahan yang baru saja dihapus.
- **Mekanik hobi** yang memerlukan nilai langsung, semua unit kontrol, dan blok pengukuran mobil lama grup Volkswagen.
- **Pengembang** yang menginginkan inti diagnostik terbuka dalam Rust, alat baris perintah, atau data mobil yang bebas.

## Mulai dari mana

| Saya ingin ... | Halaman |
|---|---|
| memasangnya | [Instalasi](Installation.md) |
| tahu adaptor mana yang harus dibeli | [Memilih adaptor](Choosing-an-adapter.md) |
| menyambung ke mobil saya untuk pertama kali | [Koneksi pertama](First-connection.md) |
| melihat-lihat tanpa mobil | [Mobil demo](Demo-car.md) |
| memahami sebuah kode kesalahan | [Kesalahan dan apa yang harus dilakukan](Faults-and-what-to-do.md) |
| tahu apakah mobil saya tercakup | [Kendaraan dan cakupan](Vehicles-and-coverage.md) |
| memperbaiki koneksi yang tidak jalan | [Pemecahan masalah](Troubleshooting.md) |
| memakainya dalam skrip | [Baris perintah](Command-line.md) |
| membangun atau mengubahnya | [Membangun dan menguji](Building-and-testing.md) |

## Semua isi wiki ini

{{map}}

## Baca ini dulu

- **Sejauh ini baru beberapa mobil asli yang dicoba.** Sebagian besar Caruspex diuji dengan unit kontrol simulasi. Daftar yang
  jujur ada di [Mobil yang sudah diuji](Tested-cars.md), dan laporan dari mobilmu sangat membantu.
- **Caruspex sebagian besar hanya membaca.** Apa yang bisa diubahnya di mobil, dan apa yang tidak pernah dilakukannya, ada di
  [Keselamatan dan batasan](Safety-and-limits.md).
- **Jangan pernah mengoperasikannya sambil menyetir.** Siapkan saat mobil terparkir.

## Tempat lain

- [Unduh rilis terbaru](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Situs dokumentasi](https://senseiissei.github.io/Caruspex/en/index.html) dalam 18 bahasa
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), prototipe untuk Chrome dan Edge yang tidak perlu dipasang
- [Basis data kode kesalahan](https://senseiissei.github.io/Caruspex/en/dtc/index.html), satu halaman per kode generik
- Pertanyaan: [tanyakan di diskusi](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) atau tulis ke [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
