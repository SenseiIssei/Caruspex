<!-- en: c2b7611d -->
# Melaporkan masalah

## Cara mudah

Tekan **Laporkan masalah** di bilah judul atau di pengaturan. Caruspex membuat laporan di perangkatmu dan menampilkan
**teks persisnya** sebelum apa pun terjadi padanya. Tambahkan satu kalimat kalau mau, lalu pilih:

| Cara | Siapa melihat apa |
|---|---|
| **Laporkan di GitHub** | laporannya publik, dengan nama akunmu |
| **Kirim lewat email** | hanya aku yang menerimanya, dengan alamat emailmu |
| **Kirim secara anonim** | hanya aku yang menerimanya, tanpa namamu; server melihat alamat IP-mu dan tidak menyimpannya |

Kamu juga bisa menyalin atau menyimpannya. Kalau server tidak bisa dijangkau, laporan menunggu di perangkatmu dan terkirim nanti. Laporan yang panjang disertakan dalam bentuk terkompresi, sebagai satu kata panjang di akhir. Kalau masih terlalu panjang, Caruspex menyalinnya dan memberi tahu di mana menempelkannya.

| Ada di laporan | Tidak pernah ada di laporan |
|---|---|
| versi, sistem, bahasa | tujuh karakter terakhir VIN |
| pesan kesalahan | nomor seri dan nomor immobiliser |
| jenis adaptor dan protokolnya | alamat dan nama adaptor |
| merek, model, dan tahun mobil | catatanmu di garasi |
| permintaan terakhir ke mobil beserta jawabannya | folder pribadimu |
| halaman dan tombol terakhir, dan apa yang sedang dilakukan program | yang kamu ketik di tempat lain |

## Unit kontrol tidak ditemukan, atau gagal tersambung

Tekan **Periksa seluruh mobil**. Tombolnya ada di samping kesalahan saat gagal tersambung, di halaman awal saat unit kontrol tidak ditemukan, di jendela untuk melaporkan masalah, dan di pengaturan. Nyalakan kunci kontak, tetap berhenti, dan tunggu beberapa menit. Caruspex hanya membaca: adaptor, mobil, setiap nilai satu kali, kesalahan, dan setiap unit kontrol.

Di akhir ada **satu berkas** dengan semua yang dikatakan adaptor dan mobil, beserta waktunya. Kamu bisa melihat semuanya dulu; yang tidak pernah ada dalam laporan juga tidak ada di sana. **Kirim berkas** mengirimnya ke serverku dan menampilkan nomor yang bisa kamu sebutkan di GitHub. Kalau tidak berhasil: **Simpan dan buka email** menyimpan berkas, menampilkannya di foldernya, dan membuka email untukku: seret berkas ke dalamnya. Jangan unggah ke GitHub, di sana semua orang bisa membacanya.

## Lewat mana

| Apa | Lokasi |
|---|---|
| ada yang tidak jalan | [laporan bug](https://github.com/SenseiIssei/Caruspex/issues/new?template=bug-report.yml) |
| jalan, atau tidak jalan, di mobil saya | [laporan uji](https://github.com/SenseiIssei/Caruspex/issues/new?template=test-report.yml) |
| ada yang saya butuhkan tapi belum ada | [permintaan fitur](https://github.com/SenseiIssei/Caruspex/issues/new?template=feature-request.yml) |
| saya punya pertanyaan | [diskusi](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) |
| celah keamanan | secara pribadi, lihat [Keamanan](Security.md) |
| pertanyaan, atau tidak punya akun GitHub | email ke [dev@senseiissei.dev](mailto:dev@senseiissei.dev) |

Bahasa Jerman maupun Inggris sama-sama boleh.

## Yang paling membantu

1. Versi Caruspex dan sistemmu.
2. Merek, model, tahun, dan mesin mobil.
3. Adaptornya, beserta nama yang tercetak di atasnya.
4. Apa yang kamu lakukan, apa yang kamu harapkan, dan apa yang terjadi.
5. Sebuah [rekaman](Reports-and-recordings.md#recordings) yang dibuat dengan **Bagikan rekaman**.

**Semua yang ada di GitHub bersifat publik.** Jangan memposting VIN lengkap, nomor polisi, atau namamu.

Saya mengurus Caruspex sendirian di waktu luang. Saya membaca setiap laporan, tetapi tidak bisa menjanjikan kapan saya sempat menanganinya.
