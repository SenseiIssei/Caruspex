<!-- en: dbd531fb -->
# Gaya kode dan aturan keselamatan

## Aturan keselamatan

Aturan ini berlaku untuk semua yang berbicara dengan mobil dan tidak bisa ditawar dalam pull request.

- **Membaca adalah bawaannya.** Menyambung, memindai, dan membaca tidak pernah mengubah apa pun di mobil.
- **Apa pun yang membuat mobil melakukan sesuatu bertanya dulu**, dengan bahasa yang jelas, dan tidak pernah mulai sendiri.
- **Jangan pernah** coding, menulis nilai adaptasi, flashing, atau menulis ke memori.
- **Jangan pernah** apa pun yang menyangkut immobiliser, kunci, jarak tempuh, tachograph, atau mematikan kontrol emisi, juga tidak secara tersembunyi atau
  untuk pengujian.
- **Jaga waktunya.** Jeda yang dibutuhkan unit kontrol asli tetap ada.
- **Data pribadi tetap pribadi.** Tidak ada VIN, tempat, atau nama yang keluar dari perangkat tanpa tindakan pengguna.

## Aturan rumah

- Pull request kecil: satu perbaikan atau satu fitur.
- Komentar menjelaskan *mengapa*, bukan apa yang dilakukan baris berikutnya.
- Bahasa sederhana di antarmuka. Yang diajak bicara adalah pemilik mobil, bukan insinyur.
- Katakan dengan jujur apa yang sudah diuji dan apa yang belum.
- Tidak ada tanda pisah panjang (U+2014 dan U+2013) di kode, komentar, dan teks.
- Tidak ada kode dari proyek GPL atau tanpa lisensi yang jelas.
- Dependensi baru memerlukan lisensi permisif. Setelahnya jalankan `python tools/gen_notices.py`.

## Rust dan TypeScript

- `cargo fmt`, dan tanpa peringatan dari `clippy`.
- Error berupa `Result<T, String>` dengan pesan yang bisa dibaca pengguna.
- `unsafe` hanya bila sistem operasi membutuhkannya, di modul yang sudah memilikinya.
- Parser tidak boleh panic, apa pun jawaban mobilnya.
- Action di workflow dikunci per commit, dengan versinya di komentar.

Selengkapnya di [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) dan [crates/README.md](../../crates/README.md).
