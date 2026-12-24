<!-- en: 7be16d1a -->
# Proses rilis

Hanya saya, sang pengelola, yang membuat rilis. Halaman ini menunjukkan caranya, supaya kamu tahu dari mana paketnya berasal.

1. `bash tools/release.sh <version>` menyiapkan sebuah branch: versi, daftar perubahan dalam bahasa Jerman dan Inggris, semua pemeriksaan, paket, sebuah
   smoke test, dan screenshot baru. Ia tidak menerbitkan apa pun.
2. Branch itu menjadi pull request seperti yang lain.
3. Setelah digabung, saya mendorong tag `v<version>`. Hanya tag yang memulai rilis.
4. CI membangun paket di Windows, Linux, dan macOS, memasang masing-masing, dan menjalankannya.
5. Job rilis menunggu audit dependensi dan sanitizer. Ia memeriksa versi, menandatangani paket pembaruan,
   dan menerbitkan semuanya beserta checksum, asal-usul build (build provenance), dan bill of materials.
6. Aplikasi Android ditandatangani di job tersendiri. Aplikasi iPhone dikirim ke TestFlight.

Pull request dan fork tidak pernah melihat kunci penandatanganan.

## Apa yang didapat pengguna

- Pembaru hanya menerima paket yang ditandatangani dengan salah satu dari dua kunci yang tertanam di aplikasi.
- Siapa pun bisa memeriksa sebuah berkas, lihat [Pembaruan dan verifikasi unduhan](Updates-and-verifying-downloads.md).

Daftar perubahan semua versi ada di [changelog](../../changelog), daftar periksanya ada di
[docs/cra/release-checklist.md](../cra/release-checklist.md).
